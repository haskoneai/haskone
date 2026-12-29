//! The Welcome page's weather, from Open-Meteo: the place the user typed is
//! looked up once (its geocoding service), then the forecast for it. Only
//! the place's name, and then its coordinates, leave the PC; it is off until
//! the user chooses a place. Each answer is kept for 20 minutes.

use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

const TIMEOUT: Duration = Duration::from_secs(10);
const LIMIT: usize = 64 * 1024;
const KEPT: Duration = Duration::from_secs(20 * 60);

/// What the forecast says now, for the place asked about.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WeatherView {
    /// The place as typed, so that an answer for an earlier one is told apart.
    pub asked: String,
    pub state: WeatherState,
    /// The place found: its name, and its region and country.
    pub place: String,
    pub region: String,
    pub temperature: f64,
    pub high: f64,
    pub low: f64,
    /// The WMO weather code.
    pub code: u8,
    /// Whether it is day there.
    pub day: bool,
    pub fahrenheit: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WeatherState {
    #[default]
    Ready,
    /// No place goes by that name.
    NotFound,
    /// The service could not be reached or answered something else.
    Failed,
}

static KEPT_ANSWER: LazyLock<Mutex<Option<(Instant, WeatherView)>>> = LazyLock::new(Mutex::default);

/// The weather at `place` (as the user typed it); None for no place.
pub fn forecast(place: &str, fahrenheit: bool) -> Option<WeatherView> {
    let place = place.trim();
    if place.is_empty() {
        return None;
    }
    if let Some((at, view)) = KEPT_ANSWER.lock().ok()?.as_ref()
        && at.elapsed() < KEPT
        && view.asked == place
        && view.fahrenheit == fahrenheit
    {
        return Some(view.clone());
    }
    let view = crate::async_runtime::block_on(ask(place, fahrenheit));
    // A failure is asked again at the next look; what was found is kept.
    if view.state != WeatherState::Failed
        && let Ok(mut kept) = KEPT_ANSWER.lock()
    {
        *kept = Some((Instant::now(), view.clone()));
    }
    Some(view)
}

async fn ask(place: &str, fahrenheit: bool) -> WeatherView {
    let failed = |state| WeatherView {
        asked: place.to_owned(),
        state,
        fahrenheit,
        ..WeatherView::default()
    };
    let Some(url) = geocoding_url(place) else {
        return failed(WeatherState::Failed);
    };
    let Ok(Some(body)) = crate::update_transport::fetch(url, TIMEOUT, LIMIT).await else {
        return failed(WeatherState::Failed);
    };
    let Some(found) = parse_place(&body) else {
        return failed(WeatherState::Failed);
    };
    let Some(found) = found else {
        return failed(WeatherState::NotFound);
    };
    let Some(url) = forecast_url(found.latitude, found.longitude, fahrenheit) else {
        return failed(WeatherState::Failed);
    };
    let Ok(Some(body)) = crate::update_transport::fetch(url, TIMEOUT, LIMIT).await else {
        return failed(WeatherState::Failed);
    };
    match parse_forecast(&body) {
        Some(now) => WeatherView {
            asked: place.to_owned(),
            state: WeatherState::Ready,
            place: found.name,
            region: found.region,
            fahrenheit,
            ..now
        },
        None => failed(WeatherState::Failed),
    }
}

#[derive(Debug, PartialEq)]
struct Found {
    name: String,
    region: String,
    latitude: f64,
    longitude: f64,
}

fn geocoding_url(place: &str) -> Option<reqwest::Url> {
    reqwest::Url::parse_with_params(
        "https://geocoding-api.open-meteo.com/v1/search",
        &[("name", place), ("count", "1"), ("format", "json")],
    )
    .ok()
}

fn forecast_url(latitude: f64, longitude: f64, fahrenheit: bool) -> Option<reqwest::Url> {
    let mut url = reqwest::Url::parse_with_params(
        "https://api.open-meteo.com/v1/forecast",
        &[
            ("latitude", latitude.to_string().as_str()),
            ("longitude", longitude.to_string().as_str()),
            ("current", "temperature_2m,weather_code,is_day"),
            ("daily", "temperature_2m_max,temperature_2m_min"),
            ("forecast_days", "1"),
            ("timezone", "auto"),
        ],
    )
    .ok()?;
    if fahrenheit {
        url.query_pairs_mut()
            .append_pair("temperature_unit", "fahrenheit");
    }
    Some(url)
}

/// The first place the geocoding answer lists: Some(None) when it lists
/// none, None when it is not such an answer.
fn parse_place(body: &[u8]) -> Option<Option<Found>> {
    let value: Value = serde_json::from_slice(body).ok()?;
    let object = value.as_object()?;
    let Some(first) = object
        .get("results")
        .and_then(Value::as_array)
        .and_then(|results| results.first())
    else {
        return Some(None);
    };
    let text = |key: &str| first.get(key).and_then(Value::as_str).unwrap_or_default();
    let region = [text("admin1"), text("country")]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    Some(Some(Found {
        name: text("name").to_owned(),
        region,
        latitude: first.get("latitude")?.as_f64()?,
        longitude: first.get("longitude")?.as_f64()?,
    }))
}

fn parse_forecast(body: &[u8]) -> Option<WeatherView> {
    let value: Value = serde_json::from_slice(body).ok()?;
    let current = value.get("current")?;
    let daily = value.get("daily")?;
    let first = |key: &str| daily.get(key)?.as_array()?.first()?.as_f64();
    Some(WeatherView {
        temperature: current.get("temperature_2m")?.as_f64()?,
        code: u8::try_from(current.get("weather_code")?.as_u64()?).ok()?,
        day: current.get("is_day").and_then(Value::as_u64) != Some(0),
        high: first("temperature_2m_max")?,
        low: first("temperature_2m_min")?,
        ..WeatherView::default()
    })
}

#[cfg(test)]
mod tests {
    use super::{Found, forecast_url, geocoding_url, parse_forecast, parse_place};

    #[test]
    fn the_place_is_found_from_the_geocoding_answer() {
        let body = br#"{"results":[{"name":"Contoso","latitude":47.6,"longitude":-122.3,
            "admin1":"Washington","country":"United States"}]}"#;
        assert_eq!(
            parse_place(body),
            Some(Some(Found {
                name: "Contoso".into(),
                region: "Washington, United States".into(),
                latitude: 47.6,
                longitude: -122.3,
            }))
        );
        assert_eq!(parse_place(br#"{"generationtime_ms":0.5}"#), Some(None));
        assert_eq!(parse_place(b"not json"), None);
    }

    #[test]
    fn the_forecast_gives_now_and_the_day() {
        let body = br#"{"current":{"temperature_2m":12.4,"weather_code":61,"is_day":0},
            "daily":{"temperature_2m_max":[14.1],"temperature_2m_min":[8.0]}}"#;
        let now = parse_forecast(body).expect("a forecast");
        assert_eq!((now.temperature, now.code, now.day), (12.4, 61, false));
        assert_eq!((now.high, now.low), (14.1, 8.0));
        assert_eq!(parse_forecast(br#"{"current":{}}"#), None);
    }

    #[test]
    fn only_the_place_and_then_its_coordinates_are_sent() {
        let url = geocoding_url("São Paulo & co").expect("a url");
        assert_eq!(url.host_str(), Some("geocoding-api.open-meteo.com"));
        assert!(url.query().unwrap().contains("name=S%C3%A3o+Paulo+%26+co"));
        let url = forecast_url(47.6, -122.3, true).expect("a url");
        assert!(url.query().unwrap().contains("temperature_unit=fahrenheit"));
        assert!(
            !forecast_url(1., 2., false)
                .unwrap()
                .query()
                .unwrap()
                .contains("unit")
        );
    }
}
