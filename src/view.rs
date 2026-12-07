//! O que a tela recebe (como JSON): textos já formatados na unidade escolhida
//! e no fuso da cidade, ícones e cores do fundo. O QML só posiciona.

use serde::Serialize;

use crate::backdrop::{Backdrop, find_backdrop};
use crate::clock::{self, DAY};
use crate::model::{Day, Hour, Place};
use crate::store::{Cache, CacheEntry, Config, Settings};
use crate::units::{self, TemperatureUnit, WindUnit};
use crate::wmo::describe;

/// Quantas horas a seção "por hora" mostra.
pub const HOURS_SHOWN: usize = 24;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct View {
    pub city: String,
    pub region: String,
    pub temperature: String,
    pub condition: &'static str,
    pub icon: &'static str,
    pub high: String,
    pub low: String,
    pub feels: String,
    pub wind: String,
    pub humidity: String,
    pub visibility: String,
    pub pressure: String,
    /// Instante Unix da atualização; o QML mostra no relógio do telefone.
    pub fetched: i64,
    pub backdrop: Backdrop,
    pub days: Vec<DayView>,
    pub hours: Vec<HourView>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DayView {
    pub weekday: String,
    pub date: String,
    pub condition: &'static str,
    pub icon: &'static str,
    pub high: String,
    pub low: String,
    pub rain: String,
    pub precipitation: String,
    pub wind: String,
    pub uv: String,
    pub sunrise: String,
    pub sunset: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HourView {
    pub hour: String,
    pub condition: &'static str,
    pub icon: &'static str,
    pub temperature: String,
    pub rain: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlaceView {
    pub name: String,
    pub region: String,
    /// Vazio enquanto o lugar não tem previsão.
    pub temperature: String,
    pub condition: &'static str,
    pub icon: &'static str,
    pub is_default: bool,
}

pub fn build_view(place: &Place, entry: &CacheEntry, settings: &Settings, now: i64) -> View {
    let forecast = &entry.forecast;
    let current = &forecast.current;
    let condition = describe(current.code);
    let degrees = settings.temperature;
    let (high, low) = forecast.find_high_low(now);
    View {
        city: place.name.clone(),
        region: place.region.clone(),
        temperature: degrees.format(current.temperature),
        condition: condition.text,
        icon: condition.icon(current.is_day),
        high: degrees.format(high),
        low: degrees.format(low),
        feels: degrees.format(current.apparent),
        wind: units::format_wind(current.wind_speed, current.wind_direction, settings.wind),
        humidity: units::format_percent(current.humidity),
        visibility: units::format_visibility(current.visibility),
        pressure: units::format_pressure(current.pressure),
        fetched: entry.fetched,
        backdrop: find_backdrop(condition.sky, current.is_day),
        days: forecast
            .upcoming_days(now)
            .map(|d| build_day_view(d, forecast.utc_offset, settings, now))
            .collect(),
        hours: forecast
            .upcoming_hours(now, HOURS_SHOWN)
            .map(|h| build_hour_view(h, forecast.utc_offset, settings.temperature))
            .collect(),
    }
}

/// "hoje" para o dia em curso; os outros pelo nome do dia da semana.
fn format_day_name(day: &Day, utc_offset: i64, now: i64) -> String {
    let is_today = day.time <= now && now < day.time + DAY;
    match is_today {
        true => "hoje".to_string(),
        false => clock::format_weekday(day.time, utc_offset).to_string(),
    }
}

fn build_day_view(day: &Day, utc_offset: i64, settings: &Settings, now: i64) -> DayView {
    let condition = describe(day.code);
    let degrees: TemperatureUnit = settings.temperature;
    let wind: WindUnit = settings.wind;
    DayView {
        weekday: format_day_name(day, utc_offset, now),
        date: clock::format_day_month(day.time, utc_offset),
        condition: condition.text,
        icon: condition.icon(true),
        high: degrees.format(day.high),
        low: degrees.format(day.low),
        rain: units::format_percent(day.rain_chance),
        precipitation: units::format_precipitation(day.precipitation),
        wind: wind.format(day.wind_max),
        uv: format!("{}", day.uv_max.round() as i64),
        sunrise: clock::format_clock(day.sunrise, utc_offset),
        sunset: clock::format_clock(day.sunset, utc_offset),
    }
}

fn build_hour_view(hour: &Hour, utc_offset: i64, degrees: TemperatureUnit) -> HourView {
    let condition = describe(hour.code);
    HourView {
        hour: clock::format_clock(hour.time, utc_offset),
        condition: condition.text,
        icon: condition.icon(hour.is_day),
        temperature: degrees.format(hour.temperature),
        rain: units::format_percent(hour.rain_chance),
    }
}

/// A tela do lugar em exibição; `None` sem lugares ou enquanto a primeira
/// previsão dele não chegou.
pub fn find_view(config: &Config, cache: &Cache, selected: usize, now: i64) -> Option<View> {
    let place = config.places.get(selected)?;
    let entry = cache.entries.get(&place.key())?;
    Some(build_view(place, entry, &config.settings, now))
}

fn build_place_view(index: usize, place: &Place, entry: Option<&CacheEntry>, degrees: TemperatureUnit) -> PlaceView {
    let current = entry.map(|e| &e.forecast.current);
    let condition = current.map(|c| describe(c.code));
    PlaceView {
        name: place.name.clone(),
        region: place.region.clone(),
        temperature: current.map(|c| degrees.format(c.temperature)).unwrap_or_default(),
        condition: condition.map(|c| c.text).unwrap_or_default(),
        icon: condition.zip(current).map(|(c, cur)| c.icon(cur.is_day)).unwrap_or_default(),
        is_default: index == 0,
    }
}

pub fn build_place_views(config: &Config, cache: &Cache) -> Vec<PlaceView> {
    config
        .places
        .iter()
        .enumerate()
        .map(|(i, p)| build_place_view(i, p, cache.entries.get(&p.key()), config.settings.temperature))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{NOW, other_place, sample_forecast, sample_place};
    use crate::wmo::Sky;

    fn sample_entry() -> CacheEntry {
        CacheEntry { fetched: 1_796_588_000, forecast: sample_forecast() }
    }

    fn metric() -> Settings {
        Settings::default()
    }

    fn imperial() -> Settings {
        Settings::from_flags(true, true, true)
    }

    #[test]
    fn current_conditions() {
        let v = build_view(&sample_place(), &sample_entry(), &metric(), NOW);
        assert_eq!(v.city, "Campo Grande");
        assert_eq!(v.region, "Mato Grosso do Sul, Brasil");
        assert_eq!(v.temperature, "27°");
        assert_eq!(v.condition, "parcialmente nublado");
        assert_eq!(v.icon, "weather_partly_cloudy_day");
        assert_eq!((v.high.as_str(), v.low.as_str()), ("31°", "19°"));
        assert_eq!(v.feels, "29°");
        assert_eq!(v.wind, "11 km/h SE");
        assert_eq!(v.humidity, "62%");
        assert_eq!(v.visibility, "24 km");
        assert_eq!(v.pressure, "1012 hPa");
        assert_eq!(v.fetched, 1_796_588_000);
        assert_eq!(v.backdrop, find_backdrop(Sky::PartlyCloudy, true));
    }

    #[test]
    fn other_units() {
        let v = build_view(&sample_place(), &sample_entry(), &imperial(), NOW);
        assert_eq!(v.temperature, "81°");
        assert_eq!((v.high.as_str(), v.low.as_str()), ("88°", "67°"));
        assert_eq!(v.wind, "3 m/s SE");
        assert_eq!(v.days[1].wind, "7 m/s");
    }

    #[test]
    fn night_changes_icon_and_backdrop() {
        let mut entry = sample_entry();
        entry.forecast.current.is_day = false;
        let v = build_view(&sample_place(), &entry, &metric(), NOW);
        assert_eq!(v.icon, "weather_partly_cloudy_night");
        assert_eq!(v.backdrop, find_backdrop(Sky::PartlyCloudy, false));
    }

    #[test]
    fn daily_forecast() {
        let v = build_view(&sample_place(), &sample_entry(), &metric(), NOW);
        assert_eq!(v.days.len(), 2);
        let today = &v.days[0];
        assert_eq!(today.weekday, "hoje");
        assert_eq!(today.date, "6/12");
        assert_eq!((today.sunrise.as_str(), today.sunset.as_str()), ("05:21", "18:45"));
        assert_eq!(today.rain, "20%");
        assert_eq!(today.precipitation, "0 mm");
        let tomorrow = &v.days[1];
        assert_eq!(tomorrow.weekday, "segunda");
        assert_eq!(tomorrow.date, "7/12");
        assert_eq!(tomorrow.condition, "trovoada");
        assert_eq!(tomorrow.icon, "weather_thunderstorm");
        assert_eq!((tomorrow.high.as_str(), tomorrow.low.as_str()), ("29°", "20°"));
        assert_eq!(tomorrow.rain, "80%");
        assert_eq!(tomorrow.precipitation, "12,4 mm");
        assert_eq!(tomorrow.wind, "25 km/h");
        assert_eq!(tomorrow.uv, "7");
    }

    #[test]
    fn a_day_later_the_old_day_is_gone() {
        let v = build_view(&sample_place(), &sample_entry(), &metric(), NOW + DAY);
        assert_eq!(v.days.len(), 1);
        assert_eq!(v.days[0].weekday, "hoje");
        assert_eq!(v.days[0].date, "7/12");
    }

    #[test]
    fn hourly_forecast_from_the_current_hour() {
        let v = build_view(&sample_place(), &sample_entry(), &metric(), NOW);
        let hours: Vec<&str> = v.hours.iter().map(|h| h.hour.as_str()).collect();
        assert_eq!(hours, vec!["16:00", "17:00"]);
        assert_eq!(v.hours[0].temperature, "28°");
        assert_eq!(v.hours[0].rain, "0%");
        assert_eq!(v.hours[1].condition, "chuva fraca");
        assert_eq!(v.hours[1].icon, "weather_rain");
        assert_eq!(v.hours[1].rain, "45%");
    }

    #[test]
    fn view_of_the_selected_place() {
        let config = Config { places: vec![sample_place(), other_place()], settings: metric() };
        let mut cache = Cache::default();
        cache.entries.insert(sample_place().key(), sample_entry());
        assert_eq!(find_view(&config, &cache, 0, NOW).map(|v| v.city), Some("Campo Grande".to_string()));
        // Lisboa ainda sem previsão, e índice fora da lista.
        assert_eq!(find_view(&config, &cache, 1, NOW), None);
        assert_eq!(find_view(&config, &cache, 9, NOW), None);
        assert_eq!(find_view(&Config::default(), &cache, 0, NOW), None);
    }

    #[test]
    fn favourite_places_list() {
        let config = Config { places: vec![sample_place(), other_place()], settings: imperial() };
        let mut cache = Cache::default();
        cache.entries.insert(sample_place().key(), sample_entry());
        let places = build_place_views(&config, &cache);
        assert_eq!(places.len(), 2);
        assert_eq!(places[0].name, "Campo Grande");
        assert!(places[0].is_default);
        assert_eq!(places[0].temperature, "81°");
        assert_eq!(places[0].icon, "weather_partly_cloudy_day");
        assert_eq!(places[0].condition, "parcialmente nublado");
        assert!(!places[1].is_default);
        assert_eq!((places[1].temperature.as_str(), places[1].icon, places[1].condition), ("", "", ""));
    }

    #[test]
    fn json_keys_for_qml() {
        let v = build_view(&sample_place(), &sample_entry(), &metric(), NOW);
        let json: serde_json::Value = serde_json::to_value(&v).unwrap();
        for key in ["city", "temperature", "condition", "icon", "high", "low", "feels", "wind", "humidity", "visibility", "pressure", "fetched", "days", "hours"] {
            assert!(json.get(key).is_some(), "falta {key}");
        }
        assert!(json["backdrop"]["top"].is_string());
        assert!(json["days"][0]["weekday"].is_string());
        assert!(json["hours"][0]["hour"].is_string());
    }
}
