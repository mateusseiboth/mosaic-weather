//! Unidades e formatação dos números do tempo. A Open-Meteo é sempre pedida
//! em °C e km/h; a conversão para o que o usuário escolheu acontece aqui.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TemperatureUnit {
    #[default]
    Celsius,
    Fahrenheit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindUnit {
    #[default]
    Kmh,
    Ms,
}

impl TemperatureUnit {
    pub fn from_fahrenheit(fahrenheit: bool) -> Self {
        match fahrenheit {
            true => Self::Fahrenheit,
            false => Self::Celsius,
        }
    }

    pub fn convert(self, celsius: f64) -> f64 {
        match self {
            Self::Celsius => celsius,
            Self::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
        }
    }

    pub fn round(self, celsius: f64) -> i64 {
        // `as` satura e transforma -0.0 em 0: nunca aparece "-0°".
        self.convert(celsius).round() as i64
    }

    pub fn format(self, celsius: f64) -> String {
        format!("{}°", self.round(celsius))
    }
}

impl WindUnit {
    pub fn from_meters_per_second(meters_per_second: bool) -> Self {
        match meters_per_second {
            true => Self::Ms,
            false => Self::Kmh,
        }
    }

    pub fn convert(self, kmh: f64) -> f64 {
        match self {
            Self::Kmh => kmh,
            Self::Ms => kmh / 3.6,
        }
    }

    fn suffix(self) -> &'static str {
        match self {
            Self::Kmh => "km/h",
            Self::Ms => "m/s",
        }
    }

    pub fn format(self, kmh: f64) -> String {
        format!("{} {}", self.convert(kmh).round() as i64, self.suffix())
    }
}

/// Rosa dos ventos de 8 pontas, em português (L = leste, O = oeste).
pub fn find_cardinal(degrees: f64) -> &'static str {
    const POINTS: [&str; 8] = ["N", "NE", "L", "SE", "S", "SO", "O", "NO"];
    let sector = ((degrees.rem_euclid(360.0) + 22.5) / 45.0).floor() as usize;
    POINTS[sector % POINTS.len()]
}

pub fn format_wind(kmh: f64, degrees: f64, unit: WindUnit) -> String {
    format!("{} {}", unit.format(kmh), find_cardinal(degrees))
}

pub fn format_visibility(meters: f64) -> String {
    match meters < 1000.0 {
        true => format!("{} m", meters.round() as i64),
        false => format!("{} km", (meters / 1000.0).round() as i64),
    }
}

pub fn format_pressure(hpa: f64) -> String {
    format!("{} hPa", hpa.round() as i64)
}

pub fn format_percent(value: f64) -> String {
    format!("{}%", value.round() as i64)
}

/// Uma casa decimal com vírgula; "0 mm" em vez de "0,0 mm".
pub fn format_precipitation(mm: f64) -> String {
    let text = format!("{mm:.1}");
    let text = text.strip_suffix(".0").unwrap_or(&text).replace('.', ",");
    format!("{text} mm")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fahrenheit_conversion() {
        let f = TemperatureUnit::Fahrenheit;
        assert_eq!(f.convert(0.0), 32.0);
        assert_eq!(f.convert(100.0), 212.0);
        assert_eq!(f.convert(-40.0), -40.0);
        assert_eq!(TemperatureUnit::Celsius.convert(27.4), 27.4);
    }

    #[test]
    fn temperatures_are_rounded_with_a_degree_sign() {
        assert_eq!(TemperatureUnit::Celsius.format(27.4), "27°");
        assert_eq!(TemperatureUnit::Celsius.format(27.5), "28°");
        assert_eq!(TemperatureUnit::Fahrenheit.format(27.4), "81°");
        assert_eq!(TemperatureUnit::Celsius.round(-3.6), -4);
        // Nada de "-0°".
        assert_eq!(TemperatureUnit::Celsius.format(-0.4), "0°");
    }

    #[test]
    fn wind_speed_units() {
        assert_eq!(WindUnit::Ms.convert(36.0), 10.0);
        assert_eq!(WindUnit::Kmh.format(11.2), "11 km/h");
        assert_eq!(WindUnit::Ms.format(11.2), "3 m/s");
    }

    #[test]
    fn units_from_settings_flags() {
        assert_eq!(TemperatureUnit::from_fahrenheit(true), TemperatureUnit::Fahrenheit);
        assert_eq!(TemperatureUnit::from_fahrenheit(false), TemperatureUnit::Celsius);
        assert_eq!(WindUnit::from_meters_per_second(true), WindUnit::Ms);
        assert_eq!(WindUnit::from_meters_per_second(false), WindUnit::Kmh);
    }

    #[test]
    fn cardinal_points_in_portuguese() {
        let cases = [
            (0.0, "N"),
            (22.4, "N"),
            (22.5, "NE"),
            (90.0, "L"),
            (135.0, "SE"),
            (180.0, "S"),
            (225.0, "SO"),
            (270.0, "O"),
            (315.0, "NO"),
            (359.0, "N"),
            (360.0, "N"),
            (-45.0, "NO"),
        ];
        for (degrees, point) in cases {
            assert_eq!(find_cardinal(degrees), point, "{degrees}°");
        }
    }

    #[test]
    fn wind_with_direction() {
        assert_eq!(format_wind(11.2, 135.0, WindUnit::Kmh), "11 km/h SE");
        assert_eq!(format_wind(11.2, 135.0, WindUnit::Ms), "3 m/s SE");
    }

    #[test]
    fn visibility_in_metres_or_kilometres() {
        assert_eq!(format_visibility(24140.0), "24 km");
        assert_eq!(format_visibility(1000.0), "1 km");
        assert_eq!(format_visibility(800.0), "800 m");
    }

    #[test]
    fn pressure_percent_and_precipitation() {
        assert_eq!(format_pressure(1012.3), "1012 hPa");
        assert_eq!(format_percent(62.0), "62%");
        assert_eq!(format_percent(44.6), "45%");
        assert_eq!(format_precipitation(12.4), "12,4 mm");
        assert_eq!(format_precipitation(0.0), "0 mm");
    }
}
