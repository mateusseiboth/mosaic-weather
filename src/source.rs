//! De onde vêm as previsões e as cidades: a Open-Meteo pela rede ou os dados
//! de demonstração. Roda na thread de trabalho (as chamadas bloqueiam).

use std::time::Duration;

use crate::clock;
use crate::demo;
use crate::model::{Forecast, Place};
use crate::openmeteo;

pub trait Source {
    fn find_forecast(&self, place: &Place) -> Result<Forecast, String>;
    fn find_places(&self, query: &str) -> Result<Vec<Place>, String>;
}

/// Fábrica: demonstração (`MOSAIC_WEATHER_DEMO=1`) ou rede.
pub fn build_source(demo: bool) -> Box<dyn Source> {
    match demo {
        true => Box::new(DemoSource),
        false => Box::new(NetworkSource::new()),
    }
}

struct NetworkSource {
    agent: ureq::Agent,
}

impl NetworkSource {
    fn new() -> Self {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
            .into();
        Self { agent }
    }

    fn read(&self, url: &str) -> Result<String, String> {
        self.agent
            .get(url)
            .header("User-Agent", concat!("mosaic-weather/", env!("CARGO_PKG_VERSION")))
            .call()
            .map_err(|e| e.to_string())?
            .body_mut()
            .read_to_string()
            .map_err(|e| e.to_string())
    }
}

impl Source for NetworkSource {
    fn find_forecast(&self, place: &Place) -> Result<Forecast, String> {
        let json = self.read(&openmeteo::build_forecast_url(place.latitude, place.longitude))?;
        openmeteo::parse_forecast(&json)
    }

    fn find_places(&self, query: &str) -> Result<Vec<Place>, String> {
        let json = self.read(&openmeteo::build_search_url(query))?;
        openmeteo::parse_search(&json)
    }
}

struct DemoSource;

impl Source for DemoSource {
    fn find_forecast(&self, place: &Place) -> Result<Forecast, String> {
        Ok(demo::build_forecast(place, clock::now()))
    }

    fn find_places(&self, query: &str) -> Result<Vec<Place>, String> {
        Ok(demo::find_places(query))
    }
}
