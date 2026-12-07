//! Modo demonstração (`MOSAIC_WEATHER_DEMO=1`): lugares e previsões
//! inventados, sem rede e sem gravar nada. Serve para capturas de tela.

use crate::clock::{DAY, HOUR};
use crate::model::{Current, Day, Forecast, Hour, Place};
use crate::store::{Cache, CacheEntry, Config, Settings};
use crate::wmo::{Sky, describe};

/// Clima típico de uma cidade de demonstração.
struct Profile {
    utc_offset: i64,
    /// Temperatura média do dia, °C.
    base: f64,
    /// Código WMO de cada um dos 10 dias.
    codes: [i32; 10],
}

static PROFILES: [Profile; 4] = [
    Profile { utc_offset: -4 * HOUR, base: 26.0, codes: [2, 95, 80, 3, 2, 1, 0, 61, 2, 1] },
    Profile { utc_offset: -3 * HOUR, base: 21.0, codes: [61, 63, 3, 2, 1, 0, 0, 2, 80, 3] },
    Profile { utc_offset: -3 * HOUR, base: 16.0, codes: [3, 45, 3, 61, 2, 2, 1, 3, 63, 2] },
    Profile { utc_offset: 0, base: 13.0, codes: [0, 1, 2, 3, 61, 80, 2, 1, 0, 0] },
];

static CITIES: [(&str, &str, f64, f64); 12] = [
    ("Campo Grande", "Mato Grosso do Sul, Brasil", -20.44278, -54.64639),
    ("São Paulo", "São Paulo, Brasil", -23.5475, -46.63611),
    ("Curitiba", "Paraná, Brasil", -25.42778, -49.27306),
    ("Lisboa", "Lisboa, Portugal", 38.71667, -9.13333),
    ("Rio de Janeiro", "Rio de Janeiro, Brasil", -22.90642, -43.18223),
    ("Belo Horizonte", "Minas Gerais, Brasil", -19.92083, -43.93778),
    ("Salvador", "Bahia, Brasil", -12.97111, -38.51083),
    ("Porto Alegre", "Rio Grande do Sul, Brasil", -30.03306, -51.23),
    ("Manaus", "Amazonas, Brasil", -3.10194, -60.025),
    ("Recife", "Pernambuco, Brasil", -8.05389, -34.88111),
    ("Porto", "Porto, Portugal", 41.14961, -8.61099),
    ("São Luís", "Maranhão, Brasil", -2.52972, -44.30278),
];

fn build_place(city: &(&str, &str, f64, f64)) -> Place {
    let (name, region, latitude, longitude) = *city;
    Place { name: name.to_string(), region: region.to_string(), latitude, longitude }
}

/// Os quatro primeiros lugares da tabela, com a previsão já "baixada".
pub fn build_store(now: i64) -> (Config, Cache) {
    let places: Vec<Place> = CITIES[..PROFILES.len()].iter().map(build_place).collect();
    let entries = places
        .iter()
        .map(|p| (p.key(), CacheEntry { fetched: now, forecast: build_forecast(p, now) }))
        .collect();
    (Config { places, settings: Settings::default() }, Cache { entries })
}

/// Perfil de cada cidade de demonstração; as demais ganham um pelas coordenadas.
fn find_profile(place: &Place) -> &'static Profile {
    let known = CITIES[..PROFILES.len()].iter().position(|c| c.0 == place.name);
    let fallback = ((place.latitude.abs() + place.longitude.abs()) * 10.0) as usize;
    &PROFILES[known.unwrap_or(fallback) % PROFILES.len()]
}

fn local_hour(time: i64, utc_offset: i64) -> i64 {
    (time + utc_offset).rem_euclid(DAY) / HOUR
}

fn is_daylight(time: i64, utc_offset: i64) -> bool {
    (6..18).contains(&local_hour(time, utc_offset))
}

/// Curva do dia: mínima às 3h, máxima às 15h.
fn temperature_at(profile: &Profile, time: i64) -> f64 {
    let hour = local_hour(time, profile.utc_offset) as f64;
    profile.base + 5.0 * ((hour - 9.0) / 24.0 * std::f64::consts::TAU).sin()
}

fn rain_chance(code: i32) -> f64 {
    match describe(code).sky {
        Sky::Storm => 85.0,
        Sky::Rain => 70.0,
        Sky::Snow => 60.0,
        Sky::Cloudy | Sky::Fog => 20.0,
        Sky::Clear | Sky::PartlyCloudy => 5.0,
    }
}

fn precipitation(code: i32) -> f64 {
    match describe(code).sky {
        Sky::Storm => 18.5,
        Sky::Rain => 6.2,
        Sky::Snow => 3.0,
        Sky::Cloudy | Sky::Fog | Sky::Clear | Sky::PartlyCloudy => 0.0,
    }
}

fn build_day(profile: &Profile, midnight: i64, index: usize) -> Day {
    let code = profile.codes[index];
    Day {
        time: midnight,
        code,
        high: profile.base + 5.0 + (index % 3) as f64,
        low: profile.base - 6.0 + (index % 2) as f64,
        rain_chance: rain_chance(code),
        sunrise: midnight + 5 * HOUR + 40 * 60,
        sunset: midnight + 18 * HOUR + 25 * 60,
        wind_max: 12.0 + 2.0 * index as f64,
        uv_max: 9.0 - (index % 4) as f64,
        precipitation: precipitation(code),
    }
}

fn build_hour(profile: &Profile, time: i64, midnight: i64) -> Hour {
    let day = (time - midnight).div_euclid(DAY).clamp(0, 9) as usize;
    let code = profile.codes[day];
    Hour {
        time,
        temperature: temperature_at(profile, time),
        code,
        rain_chance: rain_chance(code),
        is_day: is_daylight(time, profile.utc_offset),
    }
}

fn build_current(profile: &Profile, now: i64) -> Current {
    let temperature = temperature_at(profile, now);
    Current {
        time: now,
        temperature,
        apparent: temperature + 1.8,
        humidity: 64.0,
        is_day: is_daylight(now, profile.utc_offset),
        code: profile.codes[0],
        pressure: 1013.2,
        wind_speed: 11.2,
        wind_direction: 135.0,
        visibility: 24_000.0,
    }
}

pub fn build_forecast(place: &Place, now: i64) -> Forecast {
    let profile = find_profile(place);
    let midnight = (now + profile.utc_offset).div_euclid(DAY) * DAY - profile.utc_offset;
    let first_hour = now - now.rem_euclid(HOUR);
    Forecast {
        utc_offset: profile.utc_offset,
        current: build_current(profile, now),
        hours: (0..48).map(|i| build_hour(profile, first_hour + i * HOUR, midnight)).collect(),
        days: (0..10usize).map(|i| build_day(profile, midnight + i as i64 * DAY, i)).collect(),
    }
}

/// Busca de demonstração: nome sem diferenciar maiúsculas nem acentos.
pub fn find_places(query: &str) -> Vec<Place> {
    let needle = fold_accents(query.trim());
    if needle.is_empty() {
        return Vec::new();
    }
    CITIES.iter().filter(|c| fold_accents(c.0).contains(needle.as_str())).map(build_place).collect()
}

fn fold_accents(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::NOW;

    #[test]
    fn four_demo_places_with_forecasts() {
        let (config, cache) = build_store(NOW);
        let names: Vec<&str> = config.places.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["Campo Grande", "São Paulo", "Curitiba", "Lisboa"]);
        assert_eq!(config.settings, Settings::default());
        for place in &config.places {
            let entry = cache.entries.get(&place.key()).expect("previsão de demonstração");
            assert_eq!(entry.fetched, NOW);
        }
    }

    #[test]
    fn demo_forecast_covers_ten_days_and_two_days_of_hours() {
        let f = build_forecast(&demo_places()[0], NOW);
        assert_eq!(f.days.len(), 10);
        assert_eq!(f.hours.len(), 48);
        let today = f.find_today(NOW).expect("o primeiro dia é hoje");
        assert_eq!(today.time, f.days[0].time);
        assert_eq!(f.upcoming_hours(NOW, 24).count(), 24);
        assert_eq!(f.current.code, 2);
        assert_eq!(f.utc_offset, -4 * HOUR);
    }

    #[test]
    fn demo_days_are_consistent() {
        let f = build_forecast(&demo_places()[1], NOW);
        for (i, d) in f.days.iter().enumerate() {
            assert!(d.high > d.low, "dia {i}");
            assert!(d.sunrise < d.sunset, "dia {i}");
            assert!((0.0..=100.0).contains(&d.rain_chance), "dia {i}");
            assert_eq!((d.time + f.utc_offset).rem_euclid(DAY), 0, "dia {i} começa à meia-noite local");
        }
    }

    #[test]
    fn search_ignores_case_and_accents() {
        let names = |q: &str| find_places(q).into_iter().map(|p| p.name).collect::<Vec<_>>();
        assert_eq!(names("sao"), vec!["São Paulo", "São Luís"]);
        assert_eq!(names("PORTO"), vec!["Porto Alegre", "Porto"]);
        assert_eq!(names("recife"), vec!["Recife"]);
        assert!(names("xyz").is_empty());
        assert!(names("  ").is_empty());
    }

    #[test]
    fn accents_fold_to_plain_letters() {
        assert_eq!(fold_accents("São Luís, Goiânia, Paraná, Maceió, Açaí"), "sao luis, goiania, parana, maceio, acai");
    }

    fn demo_places() -> Vec<Place> {
        build_store(NOW).0.places
    }
}
