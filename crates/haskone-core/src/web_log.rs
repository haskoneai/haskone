//! How much the web server serves: requests per hour and how many failed,
//! counted from its access log (Apache's and Nginx's `combined` format). A
//! look reads only what was added since the last, and keeps counts, never
//! an address or a path. The landing page's own requests (`landing::PATH`,
//! which it repeats every few seconds while it is open) are left out.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::landing;

const HOUR: i64 = 3_600_000;
/// The most a look reads of one log: the end of a longer one.
const LOOK: u64 = 64 << 20;
/// Hours kept: the day before, for a clock that is set back.
const KEPT: i64 = 48;

/// One hour's requests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Served {
    pub requests: u64,
    /// Answered with an error (status 400 and up).
    pub failed: u64,
}

/// A log and how far it has been counted.
#[derive(Debug, Default)]
pub struct WebLog {
    path: PathBuf,
    read: u64,
    /// By hours since 1970.
    hours: BTreeMap<i64, Served>,
}

impl WebLog {
    /// Reads what `path` gained since the last look. Another log, or one
    /// that got shorter (it was emptied), is counted afresh.
    pub fn look(&mut self, path: &Path) {
        let length = std::fs::metadata(path).map_or(0, |m| m.len());
        if self.path != path || length < self.read {
            *self = Self {
                path: path.to_owned(),
                ..Self::default()
            };
        }
        if length > self.read {
            // A log that cannot be read now is read at the next look.
            let _ = self.add(length);
        }
        if let Some(newest) = self.hours.keys().next_back().copied() {
            self.hours.retain(|hour, _| *hour > newest - KEPT);
        }
    }

    fn add(&mut self, length: u64) -> std::io::Result<()> {
        let mut file = File::open(&self.path)?;
        // From inside a line: its rest is no request and counts as none.
        self.read = self.read.max(length.saturating_sub(LOOK));
        file.seek(SeekFrom::Start(self.read))?;
        let mut reader = BufReader::with_capacity(256 * 1024, file);
        let mut line = Vec::new();
        loop {
            line.clear();
            let read = reader.read_until(b'\n', &mut line)?;
            // An unfinished line waits for the next look.
            if read == 0 || line.last() != Some(&b'\n') {
                return Ok(());
            }
            self.read += read as u64;
            if let Some((at, failed)) = request(&String::from_utf8_lossy(&line)) {
                let served = self.hours.entry(at.div_euclid(HOUR)).or_default();
                served.requests += 1;
                served.failed += u64::from(failed);
            }
        }
    }

    /// The hours of a day that starts at `start` (milliseconds since 1970),
    /// up to the one `now` is in.
    pub fn day(&self, start: i64, now: i64) -> Vec<Served> {
        let first = start.div_euclid(HOUR);
        // 25 hours when daylight saving time ends.
        let last = now.div_euclid(HOUR).clamp(first, first + 24);
        (first..=last)
            .map(|hour| self.hours.get(&hour).copied().unwrap_or_default())
            .collect()
    }
}

/// When a line's request came (milliseconds since 1970) and whether it
/// failed; none for the landing page's own and for lines of another form.
fn request(line: &str) -> Option<(i64, bool)> {
    let (_, rest) = line.split_once('[')?;
    let (time, rest) = rest.split_once(']')?;
    let (_, rest) = rest.split_once('"')?;
    let (asked, rest) = rest.split_once("\" ")?;
    let path = asked.split(' ').nth(1).unwrap_or_default();
    if path.starts_with(landing::PATH) {
        return None;
    }
    let status: u16 = rest.split(' ').next()?.parse().ok()?;
    Some((moment(time)?, status >= 400))
}

/// `25/Dec/2026:06:19:54 -0600` as milliseconds since 1970.
fn moment(text: &str) -> Option<i64> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (clock, zone) = text.split_once(' ')?;
    let mut parts = clock.split(['/', ':']);
    let day: i64 = parts.next()?.parse().ok()?;
    let name = parts.next()?;
    let month = MONTHS.iter().position(|m| *m == name)? as i64 + 1;
    let mut number = || parts.next()?.parse::<i64>().ok();
    let (year, hour, minute, second) = (number()?, number()?, number()?, number()?);
    let digits = zone.strip_prefix(['+', '-'])?;
    let offset: i64 = digits.parse().ok()?;
    let offset = (offset / 100 * 60 + offset % 100) * if zone.starts_with('-') { -1 } else { 1 };
    let days = crate::clock::days_from_civil(year, month, day);
    Some((((days * 24 + hour) * 60 + minute - offset) * 60 + second) * 1000)
}

#[cfg(test)]
mod tests {
    use super::{HOUR, Served, WebLog, moment, request};
    use std::io::Write;

    fn line(time: &str, path: &str, status: u16) -> String {
        format!("::1 - - [{time}] \"GET {path} HTTP/1.1\" {status} 12 \"-\" \"Contoso\"\n")
    }

    #[test]
    fn times_are_read_with_their_offset() {
        assert_eq!(moment("01/Jan/1970:00:00:00 +0000"), Some(0));
        assert_eq!(
            moment("25/Dec/2026:06:19:54 -0630"),
            moment("25/Dec/2026:12:49:54 +0000")
        );
        assert_eq!(moment("25/Foo/2026:06:19:54 -0600"), None);
        assert_eq!(moment("nonsense"), None);
    }

    #[test]
    fn the_landing_page_and_other_lines_are_no_requests() {
        let time = "01/Jan/1970:01:00:00 +0000";
        assert_eq!(request(&line(time, "/shop", 200)), Some((HOUR, false)));
        assert_eq!(request(&line(time, "/shop", 404)), Some((HOUR, true)));
        assert_eq!(request(&line(time, "/_haskone/status.json", 200)), None);
        assert_eq!(request("half a line"), None);
    }

    #[test]
    fn a_look_counts_only_what_was_added() {
        let path = std::env::temp_dir().join(format!("haskone-web-log-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut log = WebLog::default();
        log.look(&path);
        assert_eq!(log.day(0, 2 * HOUR), vec![Served::default(); 3]);

        let first = line("01/Jan/1970:00:10:00 +0000", "/", 200);
        let second = line("01/Jan/1970:02:10:00 +0000", "/", 500);
        let (start, end) = second.split_at(20);
        std::fs::write(&path, format!("{first}{start}")).unwrap();
        log.look(&path);
        log.look(&path);
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        file.write_all(end.as_bytes()).unwrap();
        log.look(&path);
        let hours = log.day(0, 2 * HOUR);
        assert_eq!(
            hours.iter().map(|h| h.requests).collect::<Vec<_>>(),
            [1, 0, 1]
        );
        assert_eq!(hours[2].failed, 1);

        std::fs::write(&path, &first).unwrap();
        log.look(&path);
        assert_eq!(log.day(0, 2 * HOUR)[2], Served::default(), "emptied");
        let _ = std::fs::remove_file(&path);
    }
}
