//! The Welcome page's words: the greeting for the hour, the weather as told
//! by its WMO code, and how the PC is doing in one word.

/// The part of the day a greeting is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayPart {
    Morning,
    Afternoon,
    Evening,
    Night,
}

impl DayPart {
    /// The part of the day at `hour` (0–23, local time).
    pub const fn at(hour: u8) -> Self {
        match hour {
            5..=11 => DayPart::Morning,
            12..=17 => DayPart::Afternoon,
            18..=22 => DayPart::Evening,
            _ => DayPart::Night,
        }
    }

    /// The greeting's text key.
    pub const fn key(self) -> &'static str {
        match self {
            DayPart::Morning => "shell.welcome.greeting.morning",
            DayPart::Afternoon => "shell.welcome.greeting.afternoon",
            DayPart::Evening => "shell.welcome.greeting.evening",
            DayPart::Night => "shell.welcome.greeting.night",
        }
    }
}

/// The sky a WMO weather code (as Open-Meteo gives it) describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Clear,
    PartlyCloudy,
    Overcast,
    Fog,
    Drizzle,
    Rain,
    Snow,
    Thunder,
}

impl Sky {
    pub const fn of(code: u8) -> Self {
        match code {
            0 => Sky::Clear,
            1 | 2 => Sky::PartlyCloudy,
            45 | 48 => Sky::Fog,
            51..=57 => Sky::Drizzle,
            61..=67 | 80..=82 => Sky::Rain,
            71..=77 | 85 | 86 => Sky::Snow,
            95..=99 => Sky::Thunder,
            _ => Sky::Overcast,
        }
    }

    /// The sky's text key.
    pub const fn key(self) -> &'static str {
        match self {
            Sky::Clear => "shell.welcome.weather.sky.clear",
            Sky::PartlyCloudy => "shell.welcome.weather.sky.partlyCloudy",
            Sky::Overcast => "shell.welcome.weather.sky.overcast",
            Sky::Fog => "shell.welcome.weather.sky.fog",
            Sky::Drizzle => "shell.welcome.weather.sky.drizzle",
            Sky::Rain => "shell.welcome.weather.sky.rain",
            Sky::Snow => "shell.welcome.weather.sky.snow",
            Sky::Thunder => "shell.welcome.weather.sky.thunder",
        }
    }

    /// The icon for the sky, by day or by night.
    pub const fn icon(self, day: bool) -> &'static str {
        match self {
            Sky::Clear if day => "SunIcon",
            Sky::Clear => "MoonIcon",
            Sky::PartlyCloudy if day => "CloudSunIcon",
            Sky::PartlyCloudy => "CloudMoonIcon",
            Sky::Overcast => "CloudIcon",
            Sky::Fog => "CloudFogIcon",
            Sky::Drizzle => "CloudDrizzleIcon",
            Sky::Rain => "CloudRainIcon",
            Sky::Snow => "CloudSnowIcon",
            Sky::Thunder => "CloudLightningIcon",
        }
    }
}

/// How the PC is doing, for the line under the greeting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Calm,
    /// The processor is busy (80 % and more).
    Busy,
    /// Memory is nearly full (90 % and more in use).
    Crowded,
}

impl Mood {
    pub fn of(cpu: f32, memory_used: u64, memory_total: u64) -> Self {
        if memory_total > 0 && memory_used as f64 >= memory_total as f64 * 0.9 {
            Mood::Crowded
        } else if cpu >= 80. {
            Mood::Busy
        } else {
            Mood::Calm
        }
    }
}

/// Whether temperatures for the language `tag` (such as "en-US") are told
/// in degrees Fahrenheit: those of the regions that use them.
pub fn uses_fahrenheit(tag: &str) -> bool {
    let region = tag.rsplit(['-', '_']).next().unwrap_or_default();
    tag.contains(['-', '_'])
        && ["US", "LR", "BS", "BZ", "KY", "PW", "FM", "MH"]
            .iter()
            .any(|own| own.eq_ignore_ascii_case(region))
}

/// How long ago something changed, in the largest whole unit, for the
/// Welcome page's recent builds. Short units keep plurals out of the words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Since {
    JustNow,
    Minutes(u64),
    Hours(u64),
    Days(u64),
}

impl Since {
    /// `seconds` ago; a time in the future (a clock set back) reads as now.
    pub const fn of(seconds: u64) -> Self {
        match seconds {
            0..60 => Since::JustNow,
            60..3_600 => Since::Minutes(seconds / 60),
            3_600..86_400 => Since::Hours(seconds / 3_600),
            _ => Since::Days(seconds / 86_400),
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Since::JustNow => "shell.welcome.recent.justNow",
            Since::Minutes(_) => "shell.welcome.recent.minutes",
            Since::Hours(_) => "shell.welcome.recent.hours",
            Since::Days(_) => "shell.welcome.recent.days",
        }
    }

    /// The number the words take; 0 for just now.
    pub const fn count(self) -> u64 {
        match self {
            Since::JustNow => 0,
            Since::Minutes(n) | Since::Hours(n) | Since::Days(n) => n,
        }
    }
}

/// The indices of the `limit` most recently changed items, newest first;
/// items with no time (0) come last, by name.
pub fn most_recent(items: &[(&str, u64)], limit: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| {
        let (name_a, time_a) = items[a];
        let (name_b, time_b) = items[b];
        time_b.cmp(&time_a).then_with(|| name_a.cmp(name_b))
    });
    order.truncate(limit);
    order
}

/// What the Welcome page's attention line points at, most urgent first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attention {
    /// Servers of the local stack that stopped with an error.
    Failed(usize),
    /// Problems the diagnosis found in the local stack.
    Issues(usize),
    /// Memory is nearly full (`Mood::Crowded`).
    Memory,
}

/// The things that need attention now, from the server states, the number
/// of findings (None until the diagnosis ran) and how full memory is.
pub fn attention<'a>(
    states: impl IntoIterator<Item = &'a str>,
    findings: Option<usize>,
    crowded: bool,
) -> Vec<Attention> {
    let failed = states
        .into_iter()
        .filter(|state| *state == "failed")
        .count();
    let mut out = Vec::new();
    if failed > 0 {
        out.push(Attention::Failed(failed));
    }
    if let Some(found) = findings.filter(|found| *found > 0) {
        out.push(Attention::Issues(found));
    }
    if crowded {
        out.push(Attention::Memory);
    }
    out
}

/// Whether `folder` is inside the builds folder `www` (Windows paths, any
/// case, either slash): sites the stack serves from elsewhere, such as its
/// own phpMyAdmin, are tools, not builds.
pub fn in_builds(folder: &str, www: &str) -> bool {
    let norm = |path: &str| {
        path.replace('/', "\\")
            .trim_end_matches('\\')
            .to_lowercase()
    };
    let (folder, www) = (norm(folder), norm(www));
    !www.is_empty()
        && folder.len() > www.len()
        && folder.starts_with(&www)
        && folder[www.len()..].starts_with('\\')
}

#[cfg(test)]
mod tests {
    use super::{
        Attention, DayPart, Mood, Since, Sky, attention, in_builds, most_recent, uses_fahrenheit,
    };

    #[test]
    fn only_folders_in_the_builds_folder_are_builds() {
        let www = r"D:\Dev\haskone\www";
        assert!(in_builds(r"D:\Dev\haskone\www\shop", www));
        assert!(in_builds("d:/dev/haskone/www/blog", r"D:\Dev\haskone\www\"));
        assert!(!in_builds(
            r"D:\Dev\haskone\bin\phpmyadmin\phpmyadmin-5.2.2",
            www
        ));
        assert!(!in_builds(r"D:\Dev\haskone\www2\shop", www));
        assert!(!in_builds(www, www));
        assert!(!in_builds(r"D:\Dev\haskone\www\shop", ""));
    }

    #[test]
    fn times_read_in_their_largest_unit() {
        assert_eq!(Since::of(5), Since::JustNow);
        assert_eq!(Since::of(60), Since::Minutes(1));
        assert_eq!(Since::of(3_599), Since::Minutes(59));
        assert_eq!(Since::of(7_200), Since::Hours(2));
        assert_eq!(Since::of(86_400 * 3 + 5), Since::Days(3));
        assert_eq!(Since::Days(3).count(), 3);
    }

    #[test]
    fn the_newest_come_first_and_unknown_times_last() {
        let items = [
            ("old", 10),
            ("none", 0),
            ("new", 30),
            ("alpha", 0),
            ("mid", 20),
        ];
        assert_eq!(most_recent(&items, 3), vec![2, 4, 0]);
        assert_eq!(most_recent(&items, 9), vec![2, 4, 0, 3, 1]);
    }

    #[test]
    fn attention_lists_failures_then_issues_then_memory() {
        assert_eq!(attention(["running", "stopped"], Some(0), false), vec![]);
        assert_eq!(attention(["running"], None, false), vec![]);
        assert_eq!(
            attention(["failed", "running", "failed"], Some(2), true),
            vec![
                Attention::Failed(2),
                Attention::Issues(2),
                Attention::Memory
            ]
        );
    }

    #[test]
    fn each_hour_has_its_greeting() {
        assert_eq!(DayPart::at(4), DayPart::Night);
        assert_eq!(DayPart::at(5), DayPart::Morning);
        assert_eq!(DayPart::at(12), DayPart::Afternoon);
        assert_eq!(DayPart::at(18), DayPart::Evening);
        assert_eq!(DayPart::at(23), DayPart::Night);
        assert_eq!(DayPart::at(0), DayPart::Night);
    }

    #[test]
    fn weather_codes_name_the_sky() {
        assert_eq!(Sky::of(0), Sky::Clear);
        assert_eq!(Sky::of(2), Sky::PartlyCloudy);
        assert_eq!(Sky::of(3), Sky::Overcast);
        assert_eq!(Sky::of(48), Sky::Fog);
        assert_eq!(Sky::of(55), Sky::Drizzle);
        assert_eq!(Sky::of(81), Sky::Rain);
        assert_eq!(Sky::of(86), Sky::Snow);
        assert_eq!(Sky::of(96), Sky::Thunder);
        assert_eq!(Sky::Clear.icon(false), "MoonIcon");
    }

    #[test]
    fn the_pc_is_calm_until_busy_or_crowded() {
        assert_eq!(Mood::of(20., 4, 16), Mood::Calm);
        assert_eq!(Mood::of(85., 4, 16), Mood::Busy);
        assert_eq!(Mood::of(85., 15, 16), Mood::Crowded);
        assert_eq!(Mood::of(10., 0, 0), Mood::Calm);
    }

    #[test]
    fn fahrenheit_where_it_is_used() {
        assert!(uses_fahrenheit("en-US"));
        assert!(!uses_fahrenheit("en-GB"));
        assert!(!uses_fahrenheit("zh-CN"));
        assert!(!uses_fahrenheit("en"));
    }
}
