//! When coding agents worked, and in which project folder, from the
//! session files Claude Code (`~/.claude/projects/<project>/<id>.jsonl`)
//! and Codex (`~/.codex/sessions/<year>/<month>/<day>/rollout-*.jsonl`)
//! keep themselves. Only each line's time, folder and model name are kept;
//! prompts, answers and tool output are never kept, shown or logged, and
//! haskone stores no copy. Only the start and the end of a file are read,
//! as a long session's file is large.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::Deserialize;

/// A session of an agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// The agent's id (`ai_programs::Known::id`).
    pub agent: &'static str,
    /// The last part of the folder it worked in.
    pub project: String,
    /// The model last used, as the agent names it.
    pub model: Option<String>,
    /// Milliseconds since 1970.
    pub started: i64,
    pub last: i64,
    /// Its file, for its token counts (`ai_tokens`).
    pub file: PathBuf,
}

/// Read at a file's start and at its end.
const PART: u64 = 256 * 1024;

/// Files looked at, newest first: enough for a long week, and a bound on
/// what one look reads.
const FILES: usize = 40;

/// The sessions under `home` that were active in the last `within`, the
/// latest first.
pub fn recent(home: &Path, now: SystemTime, within: Duration) -> Vec<Session> {
    let mut files: Vec<(SystemTime, PathBuf, &'static str)> = Vec::new();
    // One folder per project, its sessions directly in it (an agent's own
    // helpers write in folders below, and are part of the session).
    for project in folders(&home.join(".claude").join("projects")) {
        files.extend(sessions_in(&project).map(|(at, path)| (at, path, "claude-code")));
    }
    for year in folders(&home.join(".codex").join("sessions")) {
        for month in folders(&year) {
            for day in folders(&month) {
                files.extend(sessions_in(&day).map(|(at, path)| (at, path, "codex")));
            }
        }
    }
    files.retain(|(at, ..)| now.duration_since(*at).unwrap_or_default() <= within);
    files.sort_by_key(|file| std::cmp::Reverse(file.0));
    files.truncate(FILES);
    let mut found: Vec<Session> = files
        .iter()
        .filter_map(|(_, path, agent)| read(path, agent))
        .collect();
    found.sort_by_key(|session| std::cmp::Reverse(session.last));
    found
}

fn folders(of: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(of)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
}

fn sessions_in(folder: &Path) -> impl Iterator<Item = (SystemTime, PathBuf)> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "jsonl"))
        .filter_map(|e| {
            let meta = e.metadata().ok().filter(fs::Metadata::is_file)?;
            Some((meta.modified().ok()?, e.path()))
        })
}

/// What is kept of a line; serde skips everything else unread.
#[derive(Deserialize)]
struct Line {
    timestamp: Option<String>,
    cwd: Option<String>,
    message: Option<Named>,
    /// Codex keeps the folder and the model one level down.
    payload: Option<Payload>,
}

#[derive(Deserialize)]
struct Named {
    model: Option<String>,
}

#[derive(Deserialize)]
struct Payload {
    cwd: Option<String>,
    model: Option<String>,
}

fn read(path: &Path, agent: &'static str) -> Option<Session> {
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let mut start = Vec::new();
    file.by_ref().take(PART).read_to_end(&mut start).ok()?;
    let mut text = String::from_utf8_lossy(&start).into_owned();
    if length > PART {
        file.seek(SeekFrom::Start(length.saturating_sub(PART).max(PART)))
            .ok()?;
        let mut end = Vec::new();
        file.take(PART).read_to_end(&mut end).ok()?;
        // The cut lines on both sides do not parse and drop out.
        text.push('\n');
        text.push_str(&String::from_utf8_lossy(&end));
    }
    let mut session = parse(&text, agent)?;
    session.file = path.to_owned();
    Some(session)
}

fn parse(text: &str, agent: &'static str) -> Option<Session> {
    let (mut started, mut last) = (None::<i64>, None::<i64>);
    let (mut folder, mut model) = (None::<String>, None::<String>);
    for line in text.lines() {
        let Ok(line) = serde_json::from_str::<Line>(line) else {
            continue;
        };
        if let Some(at) = line.timestamp.as_deref().and_then(millis) {
            started = Some(started.map_or(at, |s| s.min(at)));
            last = Some(last.map_or(at, |l| l.max(at)));
        }
        let (below_cwd, below_model) = line.payload.map_or((None, None), |p| (p.cwd, p.model));
        // The folder it began in; the model it uses now.
        folder = folder.or(line.cwd).or(below_cwd);
        model = line
            .message
            .and_then(|m| m.model)
            .or(below_model)
            // Claude Code's own notices, which no model wrote.
            .filter(|m| m != "<synthetic>")
            .or(model);
    }
    let folder = folder?;
    let project = folder
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .filter(|name| !name.is_empty())?
        .to_owned();
    Some(Session {
        agent,
        project,
        model,
        started: started?,
        last: last?,
        file: PathBuf::new(),
    })
}

/// `2026-12-24T18:05:09.123Z` in milliseconds since 1970.
pub(crate) fn millis(text: &str) -> Option<i64> {
    let text = text.strip_suffix('Z')?;
    let (date, time) = text.split_once('T')?;
    let mut date = date.split('-').map(|n| n.parse::<i64>().ok());
    let (year, month, day) = (date.next()??, date.next()??, date.next()??);
    let (time, fraction) = time.split_once('.').unwrap_or((time, "0"));
    let mut time = time.split(':').map(|n| n.parse::<i64>().ok());
    let (hour, minute, second) = (time.next()??, time.next()??, time.next()??);
    if !(1970..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || !(0..24).contains(&hour)
        || !(0..60).contains(&minute)
        || !(0..=60).contains(&second)
        || !fraction.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let milli: i64 = format!("{fraction:0<3}").get(..3)?.parse().ok()?;
    // Days since 1970-01-01, counting years from March.
    let y = if month <= 2 { year - 1 } else { year };
    let era_year = y % 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days =
        y / 400 * 146_097 + era_year * 365 + era_year / 4 - era_year / 100 + day_of_year - 719_468;
    Some((((days * 24 + hour) * 60 + minute) * 60 + second) * 1000 + milli)
}

#[cfg(test)]
mod tests {
    use super::{PART, millis, parse, recent};
    use std::fs;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    #[test]
    fn times_are_read_as_utc() {
        assert_eq!(millis("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(millis("2000-02-29T12:00:00.5Z"), Some(951_825_600_500));
        assert_eq!(millis("2026-12-24T18:05:09.123Z"), Some(1_798_135_509_123));
        for wrong in [
            "",
            "2026-12-24",
            "2026-13-01T00:00:00Z",
            "2026-12-24T18:05Z",
        ] {
            assert_eq!(millis(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_session_is_its_folder_model_and_times_only() {
        let text = concat!(
            r#"{"type":"mode","sessionId":"x"}"#,
            "\n",
            r#"{"type":"user","timestamp":"2026-12-24T10:00:00Z","cwd":"D:\\work\\contoso-shop","message":{"role":"user","content":"secret"}}"#,
            "\n",
            r#"{"type":"assistant","timestamp":"2026-12-24T10:30:00Z","cwd":"D:\\work\\contoso-shop\\api","message":{"model":"claude-opus-5-5","content":[]}}"#,
            "\n",
            r#"{"type":"assistant","timestamp":"2026-12-24T10:31:00Z","message":{"model":"<synthetic>"}}"#,
            "\n{\"cut",
        );
        let session = parse(text, "claude-code").unwrap();
        assert_eq!(session.project, "contoso-shop");
        assert_eq!(session.model.as_deref(), Some("claude-opus-5-5"));
        assert_eq!(session.last - session.started, 31 * 60_000);
        assert!(!format!("{session:?}").contains("secret"));

        let codex = concat!(
            r#"{"timestamp":"2026-12-24T09:00:00Z","type":"session_meta","payload":{"cwd":"/home/dev/fabrikam"}}"#,
            "\n",
            r#"{"timestamp":"2026-12-24T09:05:00Z","type":"turn_context","payload":{"model":"gpt-5"}}"#,
        );
        let session = parse(codex, "codex").unwrap();
        assert_eq!(session.project, "fabrikam");
        assert_eq!(session.model.as_deref(), Some("gpt-5"));
        assert!(parse("", "codex").is_none());
    }

    #[test]
    fn a_long_file_is_read_at_both_ends_and_an_old_one_not_at_all() {
        let home =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/ai-sessions-tests");
        let _ = fs::remove_dir_all(&home);
        let project = home.join(".claude/projects/D--work-contoso");
        fs::create_dir_all(&project).unwrap();
        let line =
            |at: &str| format!("{{\"timestamp\":\"{at}\",\"cwd\":\"D:\\\\work\\\\contoso\"}}\n");
        let filler = format!("{{\"content\":\"{}\"}}\n", "x".repeat(1000));
        let mut text = line("2026-12-24T10:00:00Z");
        text.push_str(&filler.repeat(3 * PART as usize / filler.len()));
        text.push_str(&line("2026-12-24T12:00:00Z"));
        fs::write(project.join("a.jsonl"), text).unwrap();
        fs::write(project.join("notes.txt"), "no session").unwrap();
        let now = SystemTime::now();
        let found = recent(&home, now, Duration::from_secs(3600));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].last - found[0].started, 2 * 3_600_000);
        let later = now + Duration::from_secs(7200);
        assert!(recent(&home, later, Duration::from_secs(3600)).is_empty());
        let _ = fs::remove_dir_all(&home);
    }
}
