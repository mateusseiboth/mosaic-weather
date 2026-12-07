//! O que o app guarda e mostra: lugares e a previsão de cada um, sempre em
//! °C, km/h, metros e hPa (a conversão de unidade é feita só na exibição).

use serde::{Deserialize, Serialize};

use crate::clock::{DAY, HOUR};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub name: String,
    /// Estado e país, por exemplo "Mato Grosso do Sul, Brasil".
    #[serde(default)]
    pub region: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Current {
    /// Instante Unix da medição.
    pub time: i64,
    pub temperature: f64,
    /// Sensação térmica.
    pub apparent: f64,
    /// Umidade relativa, 0 a 100.
    pub humidity: f64,
    pub is_day: bool,
    /// Código WMO.
    pub code: i32,
    /// Pressão ao nível do mar, hPa.
    pub pressure: f64,
    /// km/h.
    pub wind_speed: f64,
    /// Graus, de onde o vento vem.
    pub wind_direction: f64,
    /// Metros.
    pub visibility: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hour {
    /// Início da hora, instante Unix.
    pub time: i64,
    pub temperature: f64,
    pub code: i32,
    /// Chance de chuva, 0 a 100.
    pub rain_chance: f64,
    pub is_day: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Day {
    /// Meia-noite local do dia, instante Unix.
    pub time: i64,
    pub code: i32,
    pub high: f64,
    pub low: f64,
    pub rain_chance: f64,
    pub sunrise: i64,
    pub sunset: i64,
    /// km/h.
    pub wind_max: f64,
    pub uv_max: f64,
    /// mm no dia.
    pub precipitation: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Forecast {
    /// Deslocamento do fuso da cidade, em segundos.
    pub utc_offset: i64,
    pub current: Current,
    pub hours: Vec<Hour>,
    pub days: Vec<Day>,
}

impl Place {
    /// Chave estável do lugar (cache, duplicados): coordenadas com 2 casas,
    /// uns 1 km de precisão.
    pub fn key(&self) -> String {
        format!("{:.2},{:.2}", self.latitude, self.longitude)
    }
}

impl Forecast {
    /// Dias que ainda não terminaram; o primeiro é hoje. (Dia de 24 h: na
    /// virada do horário de verão erra por uma hora, o que não muda a lista.)
    pub fn upcoming_days(&self, now: i64) -> impl Iterator<Item = &Day> {
        self.days.iter().filter(move |d| d.time + DAY > now)
    }

    /// `count` horas a partir da hora em curso.
    pub fn upcoming_hours(&self, now: i64, count: usize) -> impl Iterator<Item = &Hour> {
        self.hours.iter().filter(move |h| h.time + HOUR > now).take(count)
    }

    /// O dia que contém `now`, se a previsão chega até ele.
    pub fn find_today(&self, now: i64) -> Option<&Day> {
        self.upcoming_days(now).next().filter(|d| d.time <= now)
    }

    /// Máxima e mínima de hoje; sem o dia de hoje, a temperatura atual.
    pub fn find_high_low(&self, now: i64) -> (f64, f64) {
        let current = self.current.temperature;
        self.find_today(now).map_or((current, current), |d| (d.high, d.low))
    }
}

#[cfg(test)]
mod tests {
    use crate::clock::{DAY, HOUR};
    use crate::fixtures::{NOW, TODAY, TOMORROW, sample_forecast, sample_place};

    #[test]
    fn place_key_uses_two_decimals() {
        assert_eq!(sample_place().key(), "-20.44,-54.65");
    }

    #[test]
    fn hours_start_at_the_current_hour() {
        let f = sample_forecast();
        let times: Vec<i64> = f.upcoming_hours(NOW, 24).map(|h| h.time).collect();
        // 16:30: a hora das 15:00 já passou, a das 16:00 ainda está valendo.
        assert_eq!(times, vec![1_796_587_200, 1_796_590_800]);
        assert_eq!(f.upcoming_hours(NOW, 1).count(), 1);
        assert_eq!(f.upcoming_hours(NOW + 2 * HOUR, 24).count(), 0);
    }

    #[test]
    fn days_that_ended_are_skipped() {
        let f = sample_forecast();
        let times: Vec<i64> = f.upcoming_days(NOW).map(|d| d.time).collect();
        assert_eq!(times, vec![TODAY, TOMORROW]);
        let later: Vec<i64> = f.upcoming_days(NOW + DAY).map(|d| d.time).collect();
        assert_eq!(later, vec![TOMORROW]);
    }

    #[test]
    fn today_is_the_day_that_contains_now() {
        let f = sample_forecast();
        assert_eq!(f.find_today(NOW).map(|d| d.time), Some(TODAY));
        assert_eq!(f.find_today(NOW + DAY).map(|d| d.time), Some(TOMORROW));
        // Cache velho: nenhum dia contém o momento atual.
        assert_eq!(f.find_today(NOW + 3 * DAY), None);
        // Cache do futuro (relógio atrasado) também não conta como hoje.
        assert_eq!(f.find_today(TODAY - HOUR), None);
    }

    #[test]
    fn high_low_of_today_or_the_current_temperature() {
        let f = sample_forecast();
        assert_eq!(f.find_high_low(NOW), (31.2, 19.4));
        assert_eq!(f.find_high_low(NOW + 3 * DAY), (27.4, 27.4));
    }
}
