//! The stack's figures that come from files: today's requests from the web
//! server's access log (`web_log`) and the room the databases and the stack
//! take (`disk_use`). The app's Localhost page and the landing page show
//! them.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::disk_use::{self, DiskUse};
use crate::stack::Stack;
use crate::web_log::WebLog;

/// Adding up the folders reads every file's size.
const SIZES_FRESH: Duration = Duration::from_secs(300);
const DAY: i64 = 24 * 3_600_000;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Figures {
    /// Requests by the hour since midnight, up to now.
    pub hours: Vec<u64>,
    /// Of those, the ones answered with an error, by the same hours.
    pub failures: Vec<u64>,
    /// Of today's requests, those answered with an error.
    pub failed: u64,
    /// Bytes; none without a database server.
    pub database: Option<u64>,
    /// Bytes of the stack folder without the projects.
    pub disk: u64,
}

/// Keeps what it has read, so that a look reads only what is new.
#[derive(Default)]
pub struct Reader {
    log: WebLog,
    sizes: Option<(Instant, DiskUse)>,
}

impl Reader {
    /// The figures at `now` (milliseconds since 1970), where the local time
    /// is `offset` seconds east of UTC.
    pub fn look(&mut self, stack: &Stack, now: i64, offset: i32) -> Figures {
        let sizes = match self.sizes {
            Some((at, sizes)) if at.elapsed() < SIZES_FRESH => sizes,
            _ => {
                let sizes = disk_use::measure(stack);
                self.sizes = Some((Instant::now(), sizes));
                sizes
            }
        };
        self.log.look(&stack.access_log());
        let hours = self.log.day(midnight(now, offset), now);
        Figures {
            hours: hours.iter().map(|hour| hour.requests).collect(),
            failures: hours.iter().map(|hour| hour.failed).collect(),
            failed: hours.iter().map(|hour| hour.failed).sum(),
            database: sizes.database,
            disk: sizes.stack,
        }
    }
}

/// When the local day `now` is in began.
fn midnight(now: i64, offset: i32) -> i64 {
    let offset = i64::from(offset) * 1000;
    (now + offset).div_euclid(DAY) * DAY - offset
}

#[cfg(test)]
mod tests {
    use super::{DAY, midnight};

    #[test]
    fn a_day_begins_at_local_midnight() {
        let hour = 3_600_000;
        assert_eq!(midnight(DAY + hour, 0), DAY);
        // 01:00 UTC is 19:00 the day before, six hours west.
        assert_eq!(midnight(DAY + hour, -6 * 3600), 6 * hour);
        assert_eq!(midnight(DAY - hour, 2 * 3600), DAY - 2 * hour);
    }
}
