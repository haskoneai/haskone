//! The bars of the AI usage charts: the router counts only the hours or
//! days on which something happened, and a chart needs the empty ones too.

use time::{Date, Duration, Month, PrimitiveDateTime, Time};

/// What was counted from `at` on: `2026-12-25`, or `2026-12-25T14:00:00`
/// for an hour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Point {
    pub at: String,
    pub requests: u64,
    pub failed: u64,
    pub tokens: u64,
}

/// The most bars a chart draws; longer spans put several days in one.
const MOST: usize = 90;

fn read(at: &str) -> Option<PrimitiveDateTime> {
    let number = |from: usize, to: usize| at.get(from..to)?.parse::<u8>().ok();
    let year = at.get(..4)?.parse().ok()?;
    let month = Month::try_from(number(5, 7)?).ok()?;
    let date = Date::from_calendar_date(year, month, number(8, 10)?).ok()?;
    let hour = number(11, 13).unwrap_or(0);
    Some(PrimitiveDateTime::new(
        date,
        Time::from_hms(hour, 0, 0).ok()?,
    ))
}

/// A bar for every hour (`24h`) or day of `range` (`7d`, `30d`, `90d`,
/// `all`) up to `now`, the local time as Unix seconds plus its offset.
pub fn bars(points: &[Point], range: &str, now: i64) -> Vec<Point> {
    let Ok(now) = time::OffsetDateTime::from_unix_timestamp(now) else {
        return Vec::new();
    };
    let hourly = range == "24h";
    let step = if hourly {
        Duration::HOUR
    } else {
        Duration::DAY
    };
    let hour = if hourly { now.hour() } else { 0 };
    let last = PrimitiveDateTime::new(
        now.date(),
        Time::from_hms(hour, 0, 0).unwrap_or(Time::MIDNIGHT),
    );
    let known: Vec<(PrimitiveDateTime, &Point)> = points
        .iter()
        .filter_map(|p| Some((read(&p.at)?, p)))
        .collect();
    let count = match range {
        "24h" => 24,
        "7d" => 7,
        "30d" => 30,
        "90d" => 90,
        _ => {
            let Some(first) = known.iter().map(|(at, _)| *at).min() else {
                return Vec::new();
            };
            // A week at least, so that one day is not one wide bar.
            ((last - first).whole_days().max(6) + 1) as usize
        }
    };
    let mut bars: Vec<Point> = (0..count)
        .map(|back| {
            let at = last - step * (count - 1 - back) as i32;
            Point {
                at: if hourly {
                    format!("{}T{:02}:00:00", at.date(), at.hour())
                } else {
                    at.date().to_string()
                },
                ..Point::default()
            }
        })
        .collect();
    for (at, point) in known {
        let back = (last - at).whole_seconds() / step.whole_seconds();
        // The edge of the span can fall inside the first hour or day.
        if (0..count as i64).contains(&back) {
            add(&mut bars[count - 1 - back as usize], point);
        }
    }
    let together = count.div_ceil(MOST);
    bars.chunks(together)
        .map(|days| {
            let mut sum = Point {
                at: days[0].at.clone(),
                ..Point::default()
            };
            for day in days {
                add(&mut sum, day);
            }
            sum
        })
        .collect()
}

fn add(sum: &mut Point, more: &Point) {
    sum.requests += more.requests;
    sum.failed += more.failed;
    sum.tokens += more.tokens;
}

#[cfg(test)]
mod tests {
    use super::{Point, bars};

    /// 2026-12-25 14:30 as local time.
    const NOW: i64 = 1_798_209_000;

    fn point(at: &str, requests: u64) -> Point {
        Point {
            at: at.into(),
            requests,
            ..Point::default()
        }
    }

    #[test]
    fn days_without_use_get_their_bar() {
        let drawn = bars(&[point("2026-12-23", 4), point("2026-12-25", 2)], "7d", NOW);
        assert_eq!(drawn.len(), 7);
        assert_eq!(drawn[0].at, "2026-12-19");
        let counts: Vec<u64> = drawn.iter().map(|b| b.requests).collect();
        assert_eq!(counts, [0, 0, 0, 0, 4, 0, 2]);
    }

    #[test]
    fn a_day_is_drawn_by_the_hour() {
        let drawn = bars(
            &[
                point("2026-12-25T14:00:00", 3),
                point("2026-12-24T14:00:00", 9),
            ],
            "24h",
            NOW,
        );
        assert_eq!(drawn.len(), 24);
        assert_eq!(drawn[23].requests, 3);
        assert_eq!(drawn[0].at, "2026-12-24T15:00:00");
        // Older than the first bar.
        assert_eq!(drawn.iter().map(|b| b.requests).sum::<u64>(), 3);
    }

    #[test]
    fn a_long_history_joins_days() {
        let drawn = bars(
            &[point("2026-01-01", 1), point("2026-12-25", 1)],
            "all",
            NOW,
        );
        assert!(drawn.len() <= super::MOST);
        assert_eq!(drawn.iter().map(|b| b.requests).sum::<u64>(), 2);
        assert!(bars(&[], "all", NOW).is_empty());
        assert_eq!(bars(&[point("2026-12-25", 1)], "all", NOW).len(), 7);
    }
}
