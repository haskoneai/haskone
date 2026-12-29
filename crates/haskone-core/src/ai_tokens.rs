//! The tokens coding agents used, from the counts Claude Code and Codex
//! write in their own session files (`ai_sessions`). Of a line only its
//! time, its message's id and its counts are read; the text around them is
//! never kept. A session's file can be hundreds of megabytes, so each is
//! read once, some of it at every look, and after that only what was added.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::ops::AddAssign;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use memchr::memmem::Finder;
use serde::Deserialize;

use crate::ai_sessions::millis;

const DAY: i64 = 24 * 3_600_000;

/// Read at one look, over all files: a second or two from a disk.
pub const LOOK: u64 = 256 * 1024 * 1024;

/// Messages remembered to tell a repeated one: an answer is written as
/// several lines, each with the counts so far.
const RECENT: usize = 32;

/// Tokens used, and the answers they were for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    /// Read for the first time, those written to the cache with them.
    pub input: u64,
    pub output: u64,
    /// Read again from the provider's cache, which costs much less.
    pub cached: u64,
    pub answers: u64,
}

impl AddAssign for Tokens {
    fn add_assign(&mut self, more: Self) {
        self.input += more.input;
        self.output += more.output;
        self.cached += more.cached;
        self.answers += more.answers;
    }
}

impl Tokens {
    /// What `self` has over `before`.
    fn over(self, before: Self) -> Self {
        Self {
            input: self.input.saturating_sub(before.input),
            output: self.output.saturating_sub(before.output),
            cached: self.cached.saturating_sub(before.cached),
            answers: self.answers.saturating_sub(before.answers),
        }
    }
}

/// A session's tokens: all of them, and those of the last days asked for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Used {
    pub all: Tokens,
    pub lately: Tokens,
}

/// One file as far as it has been read.
#[derive(Debug, Default)]
struct Tally {
    read: u64,
    /// By day since 1970.
    days: BTreeMap<i64, Tokens>,
    recent: VecDeque<(String, Tokens)>,
    /// Codex writes the session's total each time.
    total: Tokens,
}

/// The files read so far. It lives as long as the app, in memory only.
#[derive(Debug, Default)]
pub struct Tallies(HashMap<PathBuf, Tally>);

#[derive(Deserialize)]
struct Line {
    timestamp: Option<String>,
    message: Option<Message>,
    payload: Option<Payload>,
}

#[derive(Deserialize)]
struct Message {
    id: Option<String>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Usage {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    cache_creation_input_tokens: Option<u64>,
    cache_read_input_tokens: Option<u64>,
}

#[derive(Deserialize)]
struct Payload {
    info: Option<Info>,
}

#[derive(Deserialize)]
struct Info {
    total_token_usage: Option<Total>,
}

#[derive(Deserialize)]
struct Total {
    #[serde(default)]
    input_tokens: u64,
    /// Part of `input_tokens`.
    #[serde(default)]
    cached_input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
}

impl Tally {
    fn take(&mut self, line: &[u8]) {
        static CLAUDE: LazyLock<Finder<'static>> = LazyLock::new(|| Finder::new(b"\"usage\""));
        static CODEX: LazyLock<Finder<'static>> =
            LazyLock::new(|| Finder::new(b"\"total_token_usage\""));
        // Most lines, and the longest, hold no counts: they are not parsed.
        if CLAUDE.find(line).is_none() && CODEX.find(line).is_none() {
            return;
        }
        let Ok(line) = serde_json::from_slice::<Line>(line) else {
            return;
        };
        let Some(at) = line.timestamp.as_deref().and_then(millis) else {
            return;
        };
        let more = if let Some(message) = line.message {
            let (Some(id), Some(usage)) = (message.id, message.usage) else {
                return;
            };
            let now = Tokens {
                input: usage.input_tokens + usage.cache_creation_input_tokens.unwrap_or(0),
                output: usage.output_tokens,
                cached: usage.cache_read_input_tokens.unwrap_or(0),
                answers: 1,
            };
            match self.recent.iter_mut().find(|(known, _)| *known == id) {
                Some((_, before)) => {
                    let more = now.over(*before);
                    *before += more;
                    more
                }
                None => {
                    if self.recent.len() == RECENT {
                        self.recent.pop_front();
                    }
                    self.recent.push_back((id, now));
                    now
                }
            }
        } else if let Some(total) = line
            .payload
            .and_then(|p| p.info)
            .and_then(|i| i.total_token_usage)
        {
            let now = Tokens {
                input: total.input_tokens.saturating_sub(total.cached_input_tokens),
                output: total.output_tokens,
                cached: total.cached_input_tokens,
                answers: 0,
            };
            let mut more = now.over(self.total);
            // The same total again is no other answer.
            more.answers = u64::from(more != Tokens::default());
            self.total = now;
            more
        } else {
            return;
        };
        *self.days.entry(at.div_euclid(DAY)).or_default() += more;
    }

    /// Reads on in `path`, at most about `budget` bytes, which it lowers;
    /// whether the end was reached.
    fn read_on(&mut self, path: &Path, budget: &mut u64) -> Option<bool> {
        let length = fs::metadata(path).ok()?.len();
        if length < self.read {
            // Another file under the same name.
            *self = Self::default();
        }
        if length == self.read {
            return Some(true);
        }
        let mut file = File::open(path).ok()?;
        file.seek(SeekFrom::Start(self.read)).ok()?;
        let mut file = BufReader::with_capacity(1 << 20, file);
        let mut line = Vec::new();
        loop {
            if *budget == 0 {
                return Some(false);
            }
            line.clear();
            let read = file.read_until(b'\n', &mut line).ok()? as u64;
            // A line still being written waits for the next look.
            if line.last() != Some(&b'\n') {
                return Some(true);
            }
            self.read += read;
            *budget = budget.saturating_sub(read);
            self.take(&line);
        }
    }
}

/// The session's file, and those its helpers write
/// (`<session>/subagents/*.jsonl`), whose tokens are the session's too.
fn files_of(session: &Path) -> Vec<PathBuf> {
    let helpers = fs::read_dir(session.with_extension("").join("subagents"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|x| x == "jsonl"));
    std::iter::once(session.to_owned()).chain(helpers).collect()
}

impl Tallies {
    /// The tokens of the session in `file`, `lately` being those since
    /// `since` (milliseconds since 1970; whole days). None until its files
    /// have been read to the end, which `budget` spreads over looks.
    pub fn session(&mut self, file: &Path, since: i64, budget: &mut u64) -> Option<Used> {
        let mut used = Used::default();
        let mut whole = true;
        for path in files_of(file) {
            let tally = self.0.entry(path.clone()).or_default();
            whole &= tally.read_on(&path, budget) == Some(true);
            for (day, tokens) in &tally.days {
                used.all += *tokens;
                if *day >= since.div_euclid(DAY) {
                    used.lately += *tokens;
                }
            }
        }
        whole.then_some(used)
    }
}

#[cfg(test)]
mod tests {
    use super::{LOOK, Tallies, Tally, Tokens};
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;

    fn answer(at: &str, id: &str, output: u64) -> String {
        format!(
            "{{\"timestamp\":\"{at}\",\"message\":{{\"id\":\"{id}\",\"content\":\"secret\",\"usage\":{{\
             \"input_tokens\":2,\"cache_creation_input_tokens\":100,\
             \"cache_read_input_tokens\":1000,\"output_tokens\":{output}}}}}}}\n"
        )
    }

    #[test]
    fn an_answer_written_as_several_lines_counts_once() {
        let mut tally = Tally::default();
        for (id, output) in [("a", 5), ("b", 7), ("a", 40)] {
            tally.take(answer("2026-12-24T10:00:00Z", id, output).as_bytes());
        }
        tally.take(b"{\"timestamp\":\"2026-12-24T10:00:00Z\",\"text\":\"usage\"}\n");
        let all = tally.days.values().next().unwrap();
        assert_eq!(
            *all,
            Tokens {
                input: 204,
                output: 47,
                cached: 2000,
                answers: 2
            }
        );
        assert!(!format!("{tally:?}").contains("secret"));
    }

    #[test]
    #[ignore = "reads this user's own session files; prints times and totals only"]
    fn time_the_real_files() {
        let home = PathBuf::from(std::env::var_os("USERPROFILE").unwrap());
        let now = std::time::SystemTime::now();
        let week = std::time::Duration::from_secs(7 * 24 * 3600);
        let mut tallies = Tallies::default();
        for look in 0..12 {
            let start = std::time::Instant::now();
            let mut budget = LOOK;
            let sessions = crate::ai_sessions::recent(&home, now, week);
            let used: Vec<_> = sessions
                .iter()
                .map(|s| tallies.session(&s.file, 0, &mut budget))
                .collect();
            let done = used.iter().flatten().count();
            println!(
                "look {look}: {:?}, {done} of {}, read {} MB, first {:?}",
                start.elapsed(),
                used.len(),
                (LOOK - budget) >> 20,
                used.first().and_then(|u| u.map(|u| u.all))
            );
        }
    }

    #[test]
    fn codex_totals_are_taken_as_what_each_adds() {
        let total = |input: u64, cached: u64, output: u64| {
            format!(
                "{{\"timestamp\":\"2026-12-24T10:00:00Z\",\"payload\":{{\"type\":\"token_count\",\
                 \"info\":{{\"total_token_usage\":{{\"input_tokens\":{input},\
                 \"cached_input_tokens\":{cached},\"output_tokens\":{output}}}}}}}}}\n"
            )
        };
        let mut tally = Tally::default();
        for line in [total(100, 0, 10), total(100, 0, 10), total(300, 150, 25)] {
            tally.take(line.as_bytes());
        }
        assert_eq!(
            tally.days.values().copied().collect::<Vec<_>>(),
            [Tokens {
                input: 150,
                output: 25,
                cached: 150,
                answers: 2
            }]
        );
    }

    #[test]
    fn a_file_is_read_over_several_looks_then_only_what_was_added() {
        let folder =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/ai-tokens-tests");
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("s/subagents")).unwrap();
        let session = folder.join("s.jsonl");
        let mut text = answer("2026-12-01T10:00:00Z", "a", 1);
        text.push_str(&answer("2026-12-24T10:00:00Z", "b", 2));
        // Still being written.
        text.push_str("{\"timestamp\":\"2026-12-24T");
        fs::write(&session, text).unwrap();
        fs::write(
            folder.join("s/subagents/agent-1.jsonl"),
            answer("2026-12-24T11:00:00Z", "c", 4),
        )
        .unwrap();
        let since = crate::ai_sessions::millis("2026-12-20T00:00:00Z").unwrap();
        let mut tallies = Tallies::default();
        assert_eq!(tallies.session(&session, since, &mut 1), None);
        let used = tallies.session(&session, since, &mut LOOK.clone()).unwrap();
        assert_eq!((used.all.output, used.all.answers), (7, 3));
        assert_eq!((used.lately.output, used.lately.answers), (6, 2));
        let mut file = fs::OpenOptions::new().append(true).open(&session).unwrap();
        writeln!(file, "10:05:00Z\"}}").unwrap();
        file.write_all(answer("2026-12-24T12:00:00Z", "d", 8).as_bytes())
            .unwrap();
        let mut budget = LOOK;
        let used = tallies.session(&session, since, &mut budget).unwrap();
        assert_eq!(used.all.output, 15);
        assert!(LOOK - budget < 400, "only what was added is read");
        let _ = fs::remove_dir_all(&folder);
    }
}
