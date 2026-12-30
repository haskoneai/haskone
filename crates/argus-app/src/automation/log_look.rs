//! The newest entries of the local web server's logs, for the Localhost
//! page: every log in one list by time, each line without folder names,
//! address parameters and secrets (`local_server::clean`).
//!
//! The servers write the time in their own ways and zones. A line without
//! one that continues the line before (a stack trace, an indented list)
//! belongs to that entry; any other such line, as a program's own output
//! under the supervisor's dated lines, is an entry of its own, at the time
//! before it, so that its words do not colour an entry that said nothing
//! wrong.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use super::format::{local_offset, parse_time};
use super::local_server::{LocalLogs, clean, names, tail};

/// The most read of one log, from its end: a look repeats every second or
/// so while the page shows, for each log that grew.
const TAIL: u64 = 512 << 10;
/// The most lines kept of one log.
const KEPT: usize = 400;
/// The most lines of one entry.
const LINES: usize = 12;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LogEntry {
    /// The program that wrote it: `apache`, `database`, `php`, `ai`.
    pub program: String,
    /// Unix milliseconds; none when the log does not say.
    pub at: Option<i64>,
    pub text: String,
    /// An error or a warning, or a request answered with an error.
    pub wrong: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LogLook {
    /// The programs with a log.
    pub programs: Vec<String>,
    /// Newest first.
    pub entries: Vec<LogEntry>,
}

/// A log as last read: its length and time then, and its entries, oldest
/// first.
type Read = (u64, Option<SystemTime>, Vec<LogEntry>);

/// The logs read before; only one that changed is read again.
#[derive(Default)]
pub struct LogReader(Mutex<HashMap<PathBuf, Read>>);

impl LogReader {
    /// The newest `most` entries of `program`, or of every one when it is
    /// empty; with `wrong`, only what went wrong.
    pub fn look(
        &self,
        logs: &LocalLogs,
        folders: &[(String, &'static str)],
        program: &str,
        wrong: bool,
        most: usize,
    ) -> LogLook {
        let mut known = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let files: Vec<PathBuf> = names(&logs.folder)
            .into_iter()
            .map(|name| logs.folder.join(format!("{name}.log")))
            .collect();
        known.retain(|file, _| files.contains(file));
        let mut look = LogLook::default();
        for file in files {
            let Some(name) = file.file_stem().and_then(|n| n.to_str()) else {
                continue;
            };
            let writer = program_of(name).to_owned();
            let Ok(about) = std::fs::metadata(&file) else {
                continue;
            };
            let (len, changed) = (about.len(), about.modified().ok());
            if known
                .get(&file)
                .is_none_or(|(l, c, _)| (*l, *c) != (len, changed))
            {
                let read = read(&file, &writer, logs.noise, folders);
                known.insert(file.clone(), (len, changed, read));
            }
            let entries = &known[&file].2;
            if entries.is_empty() {
                continue;
            }
            if program.is_empty() || program == writer.as_str() {
                look.entries.extend(
                    entries
                        .iter()
                        .rev()
                        .filter(|entry| entry.wrong || !wrong)
                        .take(most)
                        .cloned(),
                );
            }
            if !look.programs.contains(&writer) {
                look.programs.push(writer);
            }
        }
        // Stable: entries of one log at the same moment stay in order.
        look.entries
            .sort_by_key(|entry| std::cmp::Reverse(entry.at));
        look.entries.truncate(most);
        look
    }
}

/// The program behind a log's or a server's name: `php-2`, `php-8.3-1` and
/// `php-error` are PHP's, `apache-access` is Apache's. The server of the
/// local models is part of the AI router (`ai`).
pub fn program_of(name: &str) -> &str {
    if name == "php" || name.starts_with("php-") {
        return "php";
    }
    if name == "llamacpp" {
        return "ai";
    }
    ["-access", "-error", "-init"]
        .iter()
        .find_map(|end| name.strip_suffix(end))
        .unwrap_or(name)
}

fn read(
    file: &Path,
    program: &str,
    noise: &str,
    folders: &[(String, &'static str)],
) -> Vec<LogEntry> {
    let Ok((text, _)) = tail(file, TAIL) else {
        return Vec::new();
    };
    // From the end, so that no more than needed is taken apart.
    let mut newest: Vec<(bool, LogEntry)> = text
        .lines()
        .rev()
        .filter(|line| !line.trim().is_empty() && !line.contains(noise))
        .take(KEPT)
        .map(|line| (continues(line), entry(line, program, folders)))
        .collect();
    newest.reverse();
    let mut entries: Vec<LogEntry> = Vec::with_capacity(newest.len());
    let mut lines = 0;
    for (joins, mut next) in newest {
        match entries.last_mut() {
            Some(before) if next.at.is_none() && before.at.is_some() && joins => {
                before.wrong |= next.wrong;
                lines += 1;
                if lines < LINES {
                    before.text.push('\n');
                    before.text.push_str(next.text.trim_end());
                }
            }
            before => {
                if next.at.is_none() {
                    next.at = before.and_then(|before| before.at);
                }
                lines = 1;
                entries.push(next);
            }
        }
    }
    entries
}

fn entry(line: &str, program: &str, folders: &[(String, &'static str)]) -> LogEntry {
    let (at, rest) = dated(line);
    let (text, wrong) = match at.and_then(|_| request(rest)) {
        Some((text, status)) => (text, status >= 400),
        None => (rest.to_owned(), went_wrong(rest)),
    };
    LogEntry {
        program: program.to_owned(),
        at,
        text: clean(&text, folders),
        wrong,
    }
}

/// A line's time and what is left of the line without it.
fn dated(line: &str) -> (Option<i64>, &str) {
    let said = |text: &str| parse_time(text, 0, local_offset);
    // Requests, as Apache and Nginx write them:
    // `::1 - - [25/Dec/2026:21:47:55 -0600] "GET / HTTP/1.1" 200 5`.
    if let Some((before, rest)) = line.split_once(" [")
        && before.split(' ').count() == 3
        && let Some((time, rest)) = rest.split_once("] ")
        && let Some(at) = named_month(time, '/').and_then(|time| said(&time))
    {
        return (Some(at), rest);
    }
    if let Some((time, rest)) = line.strip_prefix('[').and_then(|l| l.split_once(']')) {
        let words: Vec<&str> = time.split_whitespace().collect();
        let at = match words[..] {
            // Apache: `Fri Dec 25 19:09:24.223785 2026`, local time.
            [_, month, day, clock, year] => month_number(month)
                .and_then(|month| said(&format!("{year}-{month}-{day:0>2} {clock}"))),
            // PHP: `25-Dec-2026 21:00:00 UTC`, or the name of a zone.
            [date, clock, ref zone @ ..] if date.find('-') == Some(2) => {
                let utc = if zone.first() == Some(&"UTC") {
                    "Z"
                } else {
                    ""
                };
                named_month(&format!("{date}:{clock}{utc}"), '-').and_then(|time| said(&time))
            }
            // The stack's own notes, in UTC.
            [date, clock, ..] => said(&format!("{date}T{clock}Z")),
            _ => None,
        };
        if at.is_some() {
            return (at, rest.trim_start());
        }
    }
    // MariaDB `2026-12-25  8:16:00 0 [Warning] …`, MySQL `2026-12-25T…Z …`,
    // Nginx `2026/12/25 21:00:00 [error] …`.
    if let Some((first, rest)) = line.split_once(' ')
        && first.len() >= 10
        && first.starts_with("20")
    {
        if first.contains('T') {
            if let Some(at) = said(first) {
                return (Some(at), rest);
            }
        } else if let Some((clock, rest)) = rest.trim_start().split_once(' ')
            && let Some(at) = said(&format!("{} {clock:0>8}", first.replace('/', "-")))
        {
            return (Some(at), rest);
        }
    }
    (None, line)
}

/// `25/Dec/2026:21:47:55 -0600` as `2026-12-25T21:47:55-06:00`.
fn named_month(text: &str, between: char) -> Option<String> {
    let (date, clock) = text.split_once(':')?;
    let mut parts = date.split(between);
    let (day, month, year) = (parts.next()?, parts.next()?, parts.next()?);
    let month = month_number(month)?;
    let (clock, zone) = clock.split_once(' ').unwrap_or((clock, ""));
    let zone = zone
        .split_at_checked(3)
        .map(|(hours, minutes)| format!("{hours}:{minutes}"))
        .unwrap_or_default();
    Some(format!("{year}-{month}-{day:0>2}T{clock}{zone}"))
}

fn month_number(name: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let at = MONTHS.iter().position(|month| *month == name)?;
    Some(format!("{:02}", at + 1))
}

/// `"GET /shop HTTP/1.1" 404 196 …` as `404  GET /shop`, and the status.
fn request(text: &str) -> Option<(String, u16)> {
    let (asked, rest) = text.strip_prefix('"')?.split_once("\" ")?;
    let status: u16 = rest.split(' ').next()?.parse().ok()?;
    let asked = asked
        .rsplit_once(" HTTP/")
        .map_or(asked, |(asked, _)| asked);
    Some((format!("{status}  {asked}"), status))
}

/// Whether a line without a time carries on the one before: indented, or
/// the start of a stack trace or one of its frames.
fn continues(line: &str) -> bool {
    const STARTS: [&str; 8] = [
        "#",
        "Stack trace",
        "at ",
        "Caused by",
        "Traceback",
        "File \"",
        "}",
        ")",
    ];
    line.starts_with([' ', '\t']) || STARTS.iter().any(|start| line.starts_with(start))
}

/// Whether a line's words say that something went wrong.
fn went_wrong(line: &str) -> bool {
    const WORDS: [&str; 8] = [
        "error", "warning", "warn", "fatal", "crit", "alert", "emerg", "failed",
    ];
    line.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| WORDS.iter().any(|w| word.eq_ignore_ascii_case(w)))
}

#[cfg(test)]
mod tests {
    use super::{LogReader, continues, dated, program_of, request, went_wrong};
    use crate::automation::format::{local_offset, parse_time};
    use crate::automation::local_server::LocalLogs;

    #[test]
    fn every_server_writes_the_time_its_own_way() {
        let local = |text: &str| parse_time(text, 0, local_offset);
        for (line, time, rest) in [
            (
                r#"::1 - - [25/Dec/2026:21:47:55 -0600] "GET / HTTP/1.1" 200 5"#,
                local("2026-12-25T21:47:55-06:00"),
                r#""GET / HTTP/1.1" 200 5"#,
            ),
            (
                "[Fri Dec 25 19:09:24.223785 2026] [core:error] x",
                local("2026-12-25 19:09:24.223785"),
                "[core:error] x",
            ),
            (
                "[20-Dec-2026 21:00:00 UTC] PHP Warning: x",
                local("2026-12-20T21:00:00Z"),
                "PHP Warning: x",
            ),
            (
                "[25-Dec-2026 21:00:00 America/Chicago] x",
                local("2026-12-25 21:00:00"),
                "x",
            ),
            (
                "[2026-12-26 01:09:21 UTC supervisor] ready",
                local("2026-12-26T01:09:21Z"),
                "ready",
            ),
            (
                "2026-12-24  8:16:00 0 [Warning] x",
                local("2026-12-24 08:16:00"),
                "0 [Warning] x",
            ),
            (
                "2026-12-24T08:16:00.123456Z 0 [Note] x",
                local("2026-12-24T08:16:00.123456Z"),
                "0 [Note] x",
            ),
            (
                "2026/12/25 21:00:00 [error] x",
                local("2026-12-25 21:00:00"),
                "[error] x",
            ),
        ] {
            assert!(time.is_some(), "{line}");
            assert_eq!(dated(line), (time, rest), "{line}");
        }
        for line in [
            "#0 /shop/index.php(3)",
            "[Health] Check complete.",
            "",
            "20",
            "[",
            "é é é [é] é",
        ] {
            assert_eq!(dated(line), (None, line));
        }
    }

    #[test]
    fn requests_and_failures_are_told_apart() {
        assert_eq!(
            request(r#""GET /a b HTTP/1.1" 404 196 "-""#),
            Some(("404  GET /a b".to_owned(), 404))
        );
        assert_eq!(request("ready on port 80"), None);
        assert!(went_wrong("[core:error] x") && went_wrong("PHP Fatal error: x"));
        assert!(!went_wrong("errors: 0") && !went_wrong("ready"));
        assert!(continues("#0 D:\\www\\index.php(12): cart()") && continues("    at main()"));
        assert!(!continues("[Health] Check failed.") && !continues("listening"));
        assert_eq!(program_of("php-8.3-1"), "php");
        assert_eq!(program_of("apache-access"), "apache");
        assert_eq!(program_of("worker-mail"), "worker-mail");
    }

    #[test]
    fn logs_come_as_one_list_newest_first() {
        let folder = std::env::temp_dir().join(format!("argus-log-look-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("php-error.log"),
            "[25-Dec-2026 10:00:00 UTC] PHP Fatal error: x\n#0 a\n#1 b\n",
        )
        .unwrap();
        std::fs::write(
            folder.join("apache-access.log"),
            "::1 - - [25/Dec/2026:09:00:00 +0000] \"GET /old HTTP/1.1\" 200 5\n\
             ::1 - - [25/Dec/2026:11:00:00 +0000] \"GET /quiet HTTP/1.1\" 200 5\n\
             ::1 - - [25/Dec/2026:12:00:00 +0000] \"GET /new HTTP/1.1\" 200 5\n",
        )
        .unwrap();
        std::fs::write(folder.join("empty.log"), "").unwrap();
        let logs = LocalLogs {
            folder: folder.clone(),
            noise: "/quiet",
        };
        let reader = LogReader::default();
        let texts = |program: &str, wrong: bool, most: usize| -> Vec<String> {
            let look = reader.look(&logs, &[], program, wrong, most);
            assert_eq!(look.programs, ["apache", "php"]);
            look.entries.into_iter().map(|e| e.text).collect()
        };
        assert_eq!(
            texts("", false, 9),
            [
                "200  GET /new",
                "PHP Fatal error: x\n#0 a\n#1 b",
                "200  GET /old"
            ]
        );
        assert_eq!(texts("", false, 1), ["200  GET /new"]);
        assert!(texts("apache", true, 9).is_empty());
        assert_eq!(texts("", true, 9).len(), 1);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_programs_own_output_is_not_part_of_the_dated_line_before() {
        let folder = std::env::temp_dir().join(format!("argus-log-own-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("ai.log"),
            "[2026-12-25 12:19:53 UTC supervisor] ready on port 31415\n\
             [Health] Check failed.\n[Health] Check complete.\n",
        )
        .unwrap();
        let logs = LocalLogs {
            folder: folder.clone(),
            noise: "/quiet",
        };
        let look = LogReader::default().look(&logs, &[], "", false, 9);
        let ready = look
            .entries
            .iter()
            .find(|e| e.text.contains("ready"))
            .unwrap();
        assert!(!ready.wrong && !ready.text.contains("Health"));
        assert_eq!(look.entries.len(), 3);
        assert!(look.entries.iter().all(|e| e.at == ready.at));
        let wrong = LogReader::default().look(&logs, &[], "", true, 9);
        assert_eq!(wrong.entries.len(), 1);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
