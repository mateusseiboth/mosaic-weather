//! Dados de teste: uma resposta da Open-Meteo (com `timeformat=unixtime`)
//! para Campo Grande, recortada para 3 horas e 2 dias.

use crate::model::{Forecast, Place};
use crate::openmeteo::parse_forecast;

/// Domingo, 2026-12-06, 16:30 em Campo Grande (UTC-4).
pub const NOW: i64 = 1_796_589_000;
/// Meia-noite local de 2026-12-06 em Campo Grande.
pub const TODAY: i64 = 1_796_529_600;
pub const TOMORROW: i64 = 1_796_616_000;

pub const SAMPLE_JSON: &str = r#"{
  "latitude": -20.5, "longitude": -54.625, "generationtime_ms": 0.12,
  "utc_offset_seconds": -14400, "timezone": "America/Campo_Grande",
  "timezone_abbreviation": "GMT-4", "elevation": 530.0,
  "current_units": {"time": "unixtime", "interval": "seconds", "temperature_2m": "°C"},
  "current": {
    "time": 1796589000, "interval": 900, "temperature_2m": 27.4,
    "relative_humidity_2m": 62, "apparent_temperature": 29.1, "is_day": 1,
    "weather_code": 2, "pressure_msl": 1012.3, "wind_speed_10m": 11.2,
    "wind_direction_10m": 135, "visibility": 24140.0
  },
  "hourly_units": {"time": "unixtime", "temperature_2m": "°C"},
  "hourly": {
    "time": [1796583600, 1796587200, 1796590800],
    "temperature_2m": [28.1, 27.6, 26.9],
    "weather_code": [2, 3, 61],
    "precipitation_probability": [10, null, 45],
    "is_day": [1, 1, 1]
  },
  "daily_units": {"time": "unixtime"},
  "daily": {
    "time": [1796529600, 1796616000],
    "weather_code": [2, 95],
    "temperature_2m_max": [31.2, 29.0],
    "temperature_2m_min": [19.4, 20.1],
    "precipitation_probability_max": [20, 80],
    "sunrise": [1796548860, 1796635200],
    "sunset": [1796597100, 1796683560],
    "wind_speed_10m_max": [18.4, 25.0],
    "uv_index_max": [9.15, 7.2],
    "precipitation_sum": [0.0, 12.4]
  }
}"#;

pub fn sample_forecast() -> Forecast {
    parse_forecast(SAMPLE_JSON).expect("amostra válida")
}

pub fn sample_place() -> Place {
    Place {
        name: "Campo Grande".into(),
        region: "Mato Grosso do Sul, Brasil".into(),
        latitude: -20.44278,
        longitude: -54.64639,
    }
}

pub fn other_place() -> Place {
    Place {
        name: "Lisboa".into(),
        region: "Lisboa, Portugal".into(),
        latitude: 38.71667,
        longitude: -9.13333,
    }
}
