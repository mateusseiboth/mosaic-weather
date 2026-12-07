//! Open-Meteo (sem chave): montagem das URLs de previsão e de busca de
//! cidades, e leitura das respostas JSON para o modelo do app.

use serde::Deserialize;

use crate::model::{Current, Day, Forecast, Hour, Place};

const FORECAST_URL: &str = "https://api.open-meteo.com/v1/forecast";
const SEARCH_URL: &str = "https://geocoding-api.open-meteo.com/v1/search";

const CURRENT_FIELDS: &str = "temperature_2m,relative_humidity_2m,apparent_temperature,is_day,weather_code,\
                              pressure_msl,wind_speed_10m,wind_direction_10m,visibility";
const HOURLY_FIELDS: &str = "temperature_2m,weather_code,precipitation_probability,is_day";
const DAILY_FIELDS: &str = "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,\
                            sunrise,sunset,wind_speed_10m_max,uv_index_max,precipitation_sum";

/// Previsão de 10 dias em °C e km/h (padrão da API), instantes Unix e o
/// fuso da própria cidade (`timezone=auto`).
pub fn build_forecast_url(latitude: f64, longitude: f64) -> String {
    format!(
        "{FORECAST_URL}?latitude={latitude:.4}&longitude={longitude:.4}\
         &current={CURRENT_FIELDS}&hourly={HOURLY_FIELDS}&daily={DAILY_FIELDS}\
         &timezone=auto&forecast_days=10&timeformat=unixtime"
    )
}

pub fn build_search_url(query: &str) -> String {
    format!("{SEARCH_URL}?name={}&count=10&language=pt&format=json", encode_component(query))
}

/// Codificação percentual (RFC 3986): só letras, dígitos e `-_.~` passam.
pub fn encode_component(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => char::from(b).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Resposta da previsão. Qualquer número pode vir `null` (por exemplo a chance
// de chuva nos últimos dias); vira 0.

#[derive(Deserialize)]
struct RawForecast {
    #[serde(default)]
    utc_offset_seconds: i64,
    current: RawCurrent,
    #[serde(default)]
    hourly: RawHourly,
    #[serde(default)]
    daily: RawDaily,
}

#[derive(Deserialize)]
struct RawCurrent {
    time: i64,
    temperature_2m: Option<f64>,
    relative_humidity_2m: Option<f64>,
    apparent_temperature: Option<f64>,
    is_day: Option<f64>,
    weather_code: Option<f64>,
    pressure_msl: Option<f64>,
    wind_speed_10m: Option<f64>,
    wind_direction_10m: Option<f64>,
    visibility: Option<f64>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawHourly {
    time: Vec<i64>,
    temperature_2m: Vec<Option<f64>>,
    weather_code: Vec<Option<f64>>,
    precipitation_probability: Vec<Option<f64>>,
    is_day: Vec<Option<f64>>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawDaily {
    time: Vec<i64>,
    weather_code: Vec<Option<f64>>,
    temperature_2m_max: Vec<Option<f64>>,
    temperature_2m_min: Vec<Option<f64>>,
    precipitation_probability_max: Vec<Option<f64>>,
    sunrise: Vec<Option<i64>>,
    sunset: Vec<Option<i64>>,
    wind_speed_10m_max: Vec<Option<f64>>,
    uv_index_max: Vec<Option<f64>>,
    precipitation_sum: Vec<Option<f64>>,
}

/// Valor `i` de uma série, 0 quando falta ou é `null`.
fn at<T: Copy + Default>(series: &[Option<T>], i: usize) -> T {
    series.get(i).copied().flatten().unwrap_or_default()
}

fn value(field: Option<f64>) -> f64 {
    field.unwrap_or(0.0)
}

fn is_day(flag: f64) -> bool {
    flag >= 0.5
}

impl RawCurrent {
    fn into_current(self) -> Current {
        Current {
            time: self.time,
            temperature: value(self.temperature_2m),
            apparent: value(self.apparent_temperature),
            humidity: value(self.relative_humidity_2m),
            is_day: is_day(value(self.is_day)),
            code: value(self.weather_code) as i32,
            pressure: value(self.pressure_msl),
            wind_speed: value(self.wind_speed_10m),
            wind_direction: value(self.wind_direction_10m),
            visibility: value(self.visibility),
        }
    }
}

impl RawHourly {
    fn hour(&self, i: usize) -> Hour {
        Hour {
            time: self.time[i],
            temperature: at(&self.temperature_2m, i),
            code: at(&self.weather_code, i) as i32,
            rain_chance: at(&self.precipitation_probability, i),
            is_day: is_day(at(&self.is_day, i)),
        }
    }

    fn into_hours(self) -> Vec<Hour> {
        (0..self.time.len()).map(|i| self.hour(i)).collect()
    }
}

impl RawDaily {
    fn day(&self, i: usize) -> Day {
        Day {
            time: self.time[i],
            code: at(&self.weather_code, i) as i32,
            high: at(&self.temperature_2m_max, i),
            low: at(&self.temperature_2m_min, i),
            rain_chance: at(&self.precipitation_probability_max, i),
            sunrise: at(&self.sunrise, i),
            sunset: at(&self.sunset, i),
            wind_max: at(&self.wind_speed_10m_max, i),
            uv_max: at(&self.uv_index_max, i),
            precipitation: at(&self.precipitation_sum, i),
        }
    }

    fn into_days(self) -> Vec<Day> {
        (0..self.time.len()).map(|i| self.day(i)).collect()
    }
}

pub fn parse_forecast(json: &str) -> Result<Forecast, String> {
    let raw: RawForecast = serde_json::from_str(json).map_err(|e| e.to_string())?;
    Ok(Forecast {
        utc_offset: raw.utc_offset_seconds,
        current: raw.current.into_current(),
        hours: raw.hourly.into_hours(),
        days: raw.daily.into_days(),
    })
}

// ---------------------------------------------------------------------------
// Resposta da busca de cidades. Sem resultado, a chave `results` nem vem.

#[derive(Deserialize)]
struct RawSearch {
    #[serde(default)]
    results: Vec<RawPlace>,
}

#[derive(Deserialize)]
struct RawPlace {
    name: String,
    latitude: f64,
    longitude: f64,
    admin1: Option<String>,
    country: Option<String>,
}

impl RawPlace {
    fn into_place(self) -> Place {
        let region = [self.admin1, self.country]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        Place { name: self.name, region, latitude: self.latitude, longitude: self.longitude }
    }
}

pub fn parse_search(json: &str) -> Result<Vec<Place>, String> {
    let raw: RawSearch = serde_json::from_str(json).map_err(|e| e.to_string())?;
    Ok(raw.results.into_iter().map(RawPlace::into_place).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{SAMPLE_JSON, TODAY, TOMORROW};

    #[test]
    fn forecast_url_asks_for_everything_the_app_shows() {
        assert_eq!(
            build_forecast_url(-20.44278, -54.64639),
            "https://api.open-meteo.com/v1/forecast?latitude=-20.4428&longitude=-54.6464\
             &current=temperature_2m,relative_humidity_2m,apparent_temperature,is_day,weather_code,\
             pressure_msl,wind_speed_10m,wind_direction_10m,visibility\
             &hourly=temperature_2m,weather_code,precipitation_probability,is_day\
             &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,\
             sunrise,sunset,wind_speed_10m_max,uv_index_max,precipitation_sum\
             &timezone=auto&forecast_days=10&timeformat=unixtime"
        );
    }

    #[test]
    fn search_url_encodes_the_name() {
        assert_eq!(
            build_search_url("São Paulo"),
            "https://geocoding-api.open-meteo.com/v1/search?name=S%C3%A3o%20Paulo&count=10&language=pt&format=json"
        );
    }

    #[test]
    fn percent_encoding_keeps_only_unreserved_characters() {
        assert_eq!(encode_component("abc-XYZ_0.9~"), "abc-XYZ_0.9~");
        assert_eq!(encode_component("a&b=c"), "a%26b%3Dc");
        assert_eq!(encode_component("Goiânia"), "Goi%C3%A2nia");
    }

    #[test]
    fn parses_current_conditions() {
        let f = parse_forecast(SAMPLE_JSON).unwrap();
        assert_eq!(f.utc_offset, -14_400);
        let c = &f.current;
        assert_eq!(c.time, 1_796_589_000);
        assert_eq!(c.temperature, 27.4);
        assert_eq!(c.apparent, 29.1);
        assert_eq!(c.humidity, 62.0);
        assert!(c.is_day);
        assert_eq!(c.code, 2);
        assert_eq!(c.pressure, 1012.3);
        assert_eq!(c.wind_speed, 11.2);
        assert_eq!(c.wind_direction, 135.0);
        assert_eq!(c.visibility, 24_140.0);
    }

    #[test]
    fn parses_hours_with_missing_values_as_zero() {
        let f = parse_forecast(SAMPLE_JSON).unwrap();
        assert_eq!(f.hours.len(), 3);
        assert_eq!(f.hours[0].time, 1_796_583_600);
        assert_eq!(f.hours[0].temperature, 28.1);
        assert_eq!(f.hours[0].rain_chance, 10.0);
        assert_eq!(f.hours[1].rain_chance, 0.0);
        assert_eq!(f.hours[2].code, 61);
        assert!(f.hours[2].is_day);
    }

    #[test]
    fn parses_days() {
        let f = parse_forecast(SAMPLE_JSON).unwrap();
        assert_eq!(f.days.len(), 2);
        let today = &f.days[0];
        assert_eq!((today.time, today.code, today.high, today.low), (TODAY, 2, 31.2, 19.4));
        assert_eq!((today.sunrise, today.sunset), (1_796_548_860, 1_796_597_100));
        let tomorrow = &f.days[1];
        assert_eq!((tomorrow.time, tomorrow.code), (TOMORROW, 95));
        assert_eq!(tomorrow.rain_chance, 80.0);
        assert_eq!(tomorrow.wind_max, 25.0);
        assert_eq!(tomorrow.uv_max, 7.2);
        assert_eq!(tomorrow.precipitation, 12.4);
    }

    #[test]
    fn night_comes_from_is_day_zero() {
        let json = SAMPLE_JSON.replace("\"is_day\": 1,", "\"is_day\": 0,");
        assert!(!parse_forecast(&json).unwrap().current.is_day);
    }

    #[test]
    fn broken_answers_are_errors() {
        assert!(parse_forecast("").is_err());
        assert!(parse_forecast("{}").is_err());
        assert!(parse_forecast(r#"{"error": true, "reason": "Latitude must be in range"}"#).is_err());
    }

    #[test]
    fn parses_search_results_with_region() {
        let json = r#"{
          "results": [
            {"id": 3467747, "name": "Campo Grande", "latitude": -20.44278, "longitude": -54.64639,
             "country_code": "BR", "admin1": "Mato Grosso do Sul", "country": "Brasil"},
            {"id": 1, "name": "Campo Grande", "latitude": -22.9, "longitude": -43.56, "country": "Brasil"},
            {"id": 2, "name": "Atlantis", "latitude": 1.0, "longitude": 2.0}
          ],
          "generationtime_ms": 0.5
        }"#;
        let places = parse_search(json).unwrap();
        assert_eq!(places.len(), 3);
        assert_eq!(places[0].name, "Campo Grande");
        assert_eq!(places[0].region, "Mato Grosso do Sul, Brasil");
        assert_eq!((places[0].latitude, places[0].longitude), (-20.44278, -54.64639));
        assert_eq!(places[1].region, "Brasil");
        assert_eq!(places[2].region, "");
    }

    #[test]
    fn search_without_results_is_empty() {
        assert_eq!(parse_search(r#"{"generationtime_ms": 0.3}"#).unwrap(), Vec::new());
        assert!(parse_search("not json").is_err());
    }
}
