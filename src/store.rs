//! Arquivos do app:
//! - `~/.config/mosaic/weather.json`: lugares favoritos (o primeiro é o padrão) e configurações;
//! - `~/.cache/mosaic/weather.json`: última previsão de cada lugar;
//! - `~/.cache/mosaic/weather-tile.json`: resumo do lugar padrão para o bloco dinâmico do shell.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::model::{Forecast, Place};
use crate::units::{TemperatureUnit, WindUnit};
use crate::wmo::describe;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub temperature: TemperatureUnit,
    pub wind: WindUnit,
    pub auto_refresh: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { temperature: TemperatureUnit::Celsius, wind: WindUnit::Kmh, auto_refresh: true }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub places: Vec<Place>,
    pub settings: Settings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CacheEntry {
    /// Quando a previsão chegou, instante Unix.
    pub fetched: i64,
    pub forecast: Forecast,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Cache {
    /// Por `Place::key()`.
    pub entries: BTreeMap<String, CacheEntry>,
}

/// O contrato com o shell (bloco dinâmico do Clima). Temperaturas inteiras,
/// já na unidade escolhida pelo usuário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub city: String,
    pub temp: i64,
    pub condition: String,
    pub icon: String,
    pub high: i64,
    pub low: i64,
    pub updated: i64,
}

#[derive(Debug, Clone, Default)]
pub struct Paths {
    pub config: PathBuf,
    pub cache: PathBuf,
    pub tile: PathBuf,
}

impl Settings {
    /// As três escolhas da página de configurações.
    pub fn from_flags(fahrenheit: bool, meters_per_second: bool, auto_refresh: bool) -> Self {
        Self {
            temperature: TemperatureUnit::from_fahrenheit(fahrenheit),
            wind: WindUnit::from_meters_per_second(meters_per_second),
            auto_refresh,
        }
    }
}

impl Config {
    /// Acrescenta no fim da lista; se o lugar já está salvo, devolve o índice dele.
    pub fn add(&mut self, place: Place) -> usize {
        let key = place.key();
        if let Some(index) = self.places.iter().position(|p| p.key() == key) {
            return index;
        }
        self.places.push(place);
        self.places.len() - 1
    }

    pub fn remove(&mut self, index: usize) {
        if index >= self.places.len() {
            return;
        }
        self.places.remove(index);
    }

    /// O padrão é sempre o primeiro da lista.
    pub fn set_default(&mut self, index: usize) {
        if index >= self.places.len() {
            return;
        }
        let place = self.places.remove(index);
        self.places.insert(0, place);
    }
}

impl Cache {
    /// Esquece a previsão de lugares que saíram da lista.
    pub fn retain_places(&mut self, places: &[Place]) {
        let keys: Vec<String> = places.iter().map(Place::key).collect();
        self.entries.retain(|key, _| keys.contains(key));
    }
}

impl Paths {
    /// `$XDG_CONFIG_HOME` e `$XDG_CACHE_HOME`, ou `~/.config` e `~/.cache`.
    pub fn find() -> Self {
        let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        Self::from_dirs(
            find_xdg_dir("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config")),
            find_xdg_dir("XDG_CACHE_HOME").unwrap_or_else(|| home.join(".cache")),
        )
    }

    fn from_dirs(config_home: PathBuf, cache_home: PathBuf) -> Self {
        let cache = cache_home.join("mosaic");
        Self {
            config: config_home.join("mosaic").join("weather.json"),
            cache: cache.join("weather.json"),
            tile: cache.join("weather-tile.json"),
        }
    }
}

fn find_xdg_dir(variable: &str) -> Option<PathBuf> {
    std::env::var(variable).ok().filter(|dir| !dir.is_empty()).map(PathBuf::from)
}

pub fn build_tile(place: &Place, entry: &CacheEntry, unit: TemperatureUnit, now: i64) -> Tile {
    let current = &entry.forecast.current;
    let condition = describe(current.code);
    let (high, low) = entry.forecast.find_high_low(now);
    Tile {
        city: place.name.clone(),
        temp: unit.round(current.temperature),
        condition: condition.text.to_string(),
        icon: condition.icon(current.is_day).to_string(),
        high: unit.round(high),
        low: unit.round(low),
        updated: entry.fetched,
    }
}

/// O bloco mostra o lugar padrão; sem lugar ou sem previsão, não há bloco.
pub fn build_default_tile(config: &Config, cache: &Cache, now: i64) -> Option<Tile> {
    let place = config.places.first()?;
    let entry = cache.entries.get(&place.key())?;
    Some(build_tile(place, entry, config.settings.temperature, now))
}

/// Índice do lugar em exibição depois de remover `removed`. Se era ele, volta ao padrão.
pub fn follow_removal(selected: usize, removed: usize, remaining: usize) -> usize {
    let moved = match removed.cmp(&selected) {
        Ordering::Less => selected - 1,
        Ordering::Equal => 0,
        Ordering::Greater => selected,
    };
    moved.min(remaining.saturating_sub(1))
}

/// Índice do lugar em exibição depois de `promoted` ir para o topo da lista.
pub fn follow_default(selected: usize, promoted: usize) -> usize {
    match selected.cmp(&promoted) {
        Ordering::Equal => 0,
        Ordering::Less => selected + 1,
        Ordering::Greater => selected,
    }
}

/// Arquivo ausente ou ilegível vale o padrão do tipo.
pub fn read_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) {
    let Ok(json) = serde_json::to_string_pretty(value) else { return };
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    // Escreve e renomeia: um travamento nunca deixa meio arquivo para trás
    // (nem para o shell, que lê o bloco a qualquer momento).
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, json).is_ok() {
        let _ = fs::rename(&tmp, path);
    }
}

pub fn remove_file(path: &Path) {
    let _ = fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{NOW, other_place, sample_forecast, sample_place};

    fn sample_entry() -> CacheEntry {
        CacheEntry { fetched: 1_796_588_000, forecast: sample_forecast() }
    }

    fn sample_config() -> Config {
        Config { places: vec![sample_place(), other_place()], settings: Settings::default() }
    }

    #[test]
    fn settings_default_to_celsius_kmh_and_auto_refresh() {
        let s = Settings::default();
        assert_eq!((s.temperature, s.wind, s.auto_refresh), (TemperatureUnit::Celsius, WindUnit::Kmh, true));
    }

    #[test]
    fn settings_from_the_settings_page_flags() {
        let s = Settings::from_flags(true, true, false);
        assert_eq!((s.temperature, s.wind, s.auto_refresh), (TemperatureUnit::Fahrenheit, WindUnit::Ms, false));
    }

    #[test]
    fn settings_json() {
        let s = Settings::from_flags(true, true, false);
        assert_eq!(
            serde_json::to_string(&s).unwrap(),
            r#"{"temperature":"fahrenheit","wind":"ms","auto_refresh":false}"#
        );
    }

    #[test]
    fn partial_config_files_fill_in_defaults() {
        let empty: Config = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, Config::default());
        let only_places: Config = serde_json::from_str(r#"{"places":[]}"#).unwrap();
        assert_eq!(only_places.settings, Settings::default());
        let only_unit: Config = serde_json::from_str(r#"{"settings":{"temperature":"fahrenheit"}}"#).unwrap();
        assert_eq!(only_unit.settings.temperature, TemperatureUnit::Fahrenheit);
        assert!(only_unit.settings.auto_refresh);
    }

    #[test]
    fn config_round_trip() {
        let config = sample_config();
        let json = serde_json::to_string(&config).unwrap();
        assert_eq!(serde_json::from_str::<Config>(&json).unwrap(), config);
        assert!(json.starts_with(r#"{"places":[{"name":"Campo Grande","region":"Mato Grosso do Sul, Brasil","#));
    }

    #[test]
    fn adding_a_place_twice_keeps_one() {
        let mut config = Config::default();
        assert_eq!(config.add(sample_place()), 0);
        assert_eq!(config.add(other_place()), 1);
        let mut nearby = sample_place();
        nearby.latitude += 0.001;
        assert_eq!(config.add(nearby), 0);
        assert_eq!(config.places.len(), 2);
    }

    #[test]
    fn removing_ignores_out_of_range() {
        let mut config = sample_config();
        config.remove(5);
        assert_eq!(config.places.len(), 2);
        config.remove(0);
        assert_eq!(config.places, vec![other_place()]);
    }

    #[test]
    fn set_default_moves_the_place_to_the_front() {
        let mut config = sample_config();
        config.set_default(1);
        assert_eq!(config.places, vec![other_place(), sample_place()]);
        config.set_default(7);
        assert_eq!(config.places, vec![other_place(), sample_place()]);
    }

    #[test]
    fn selection_follows_a_removal() {
        assert_eq!(follow_removal(2, 0, 2), 1);
        assert_eq!(follow_removal(1, 1, 2), 0);
        assert_eq!(follow_removal(0, 2, 2), 0);
        assert_eq!(follow_removal(1, 1, 1), 0);
        assert_eq!(follow_removal(0, 0, 0), 0);
    }

    #[test]
    fn selection_follows_a_new_default() {
        assert_eq!(follow_default(2, 2), 0);
        assert_eq!(follow_default(0, 2), 1);
        assert_eq!(follow_default(1, 2), 2);
        assert_eq!(follow_default(3, 2), 3);
    }

    #[test]
    fn cache_round_trip() {
        let mut cache = Cache::default();
        cache.entries.insert(sample_place().key(), sample_entry());
        let json = serde_json::to_string(&cache).unwrap();
        assert_eq!(serde_json::from_str::<Cache>(&json).unwrap(), cache);
        assert!(json.starts_with(r#"{"entries":{"-20.44,-54.65":{"fetched":1796588000,"forecast":{"utc_offset":-14400,"#));
    }

    #[test]
    fn cache_forgets_removed_places() {
        let mut cache = Cache::default();
        cache.entries.insert(sample_place().key(), sample_entry());
        cache.entries.insert(other_place().key(), sample_entry());
        cache.retain_places(&[other_place()]);
        assert_eq!(cache.entries.keys().cloned().collect::<Vec<_>>(), vec![other_place().key()]);
    }

    #[test]
    fn tile_json_is_the_shell_contract() {
        let tile = build_tile(&sample_place(), &sample_entry(), TemperatureUnit::Celsius, NOW);
        assert_eq!(
            serde_json::to_string(&tile).unwrap(),
            r#"{"city":"Campo Grande","temp":27,"condition":"parcialmente nublado","icon":"weather_partly_cloudy_day","high":31,"low":19,"updated":1796588000}"#
        );
    }

    #[test]
    fn tile_uses_the_chosen_unit() {
        let tile = build_tile(&sample_place(), &sample_entry(), TemperatureUnit::Fahrenheit, NOW);
        assert_eq!((tile.temp, tile.high, tile.low), (81, 88, 67));
    }

    #[test]
    fn tile_is_for_the_default_place() {
        let mut cache = Cache::default();
        cache.entries.insert(sample_place().key(), sample_entry());
        let tile = build_default_tile(&sample_config(), &cache, NOW).unwrap();
        assert_eq!(tile.city, "Campo Grande");

        let mut swapped = sample_config();
        swapped.set_default(1);
        // Lisboa ainda não tem previsão: sem bloco.
        assert_eq!(build_default_tile(&swapped, &cache, NOW), None);
        assert_eq!(build_default_tile(&Config::default(), &cache, NOW), None);
    }

    #[test]
    fn paths_follow_xdg_dirs() {
        let p = Paths::from_dirs(PathBuf::from("/c"), PathBuf::from("/k"));
        assert_eq!(p.config, PathBuf::from("/c/mosaic/weather.json"));
        assert_eq!(p.cache, PathBuf::from("/k/mosaic/weather.json"));
        assert_eq!(p.tile, PathBuf::from("/k/mosaic/weather-tile.json"));
    }

    #[test]
    fn files_are_written_and_read_back() {
        let dir = std::env::temp_dir().join(format!("mosaic-weather-test-{}", std::process::id()));
        let path = dir.join("mosaic/weather.json");
        assert_eq!(read_json::<Config>(&path), Config::default());

        write_json(&path, &sample_config());
        assert_eq!(read_json::<Config>(&path), sample_config());
        assert!(!path.with_extension("json.tmp").exists());

        fs::write(&path, "{ quebrado").unwrap();
        assert_eq!(read_json::<Config>(&path), Config::default());

        remove_file(&path);
        assert!(!path.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
