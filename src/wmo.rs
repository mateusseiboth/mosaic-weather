//! Códigos de tempo WMO (os que a Open-Meteo devolve em `weather_code`):
//! texto em pt-BR, ícone do conjunto Mosaic.Controls e a família do céu,
//! que escolhe a cor do fundo.

/// Família do tempo; decide a cor do fundo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    Clear,
    PartlyCloudy,
    Cloudy,
    Fog,
    Rain,
    Storm,
    Snow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Condition {
    pub text: &'static str,
    pub sky: Sky,
    day_icon: &'static str,
    night_icon: &'static str,
}

impl Condition {
    pub fn icon(&self, is_day: bool) -> &'static str {
        match is_day {
            true => self.day_icon,
            false => self.night_icon,
        }
    }
}

const SUN: &str = "weather_sunny";
const MOON: &str = "weather_moon";
const PARTLY_DAY: &str = "weather_partly_cloudy_day";
const PARTLY_NIGHT: &str = "weather_partly_cloudy_night";
const CLOUD: &str = "weather_cloudy";
const FOG: &str = "weather_fog";
const DRIZZLE: &str = "weather_drizzle";
const RAIN: &str = "weather_rain";
const SLEET: &str = "weather_rain_snow";
const SNOW: &str = "weather_snow";
const SNOWFLAKE: &str = "weather_snowflake";
const SHOWERS_DAY: &str = "weather_rain_showers_day";
const SHOWERS_NIGHT: &str = "weather_rain_showers_night";
const SNOW_SHOWERS_DAY: &str = "weather_snow_shower_day";
const SNOW_SHOWERS_NIGHT: &str = "weather_snow_shower_night";
const THUNDER: &str = "weather_thunderstorm";

const fn condition(text: &'static str, sky: Sky, day_icon: &'static str, night_icon: &'static str) -> Condition {
    Condition { text, sky, day_icon, night_icon }
}

/// Mesmo ícone de dia e de noite.
const fn same(text: &'static str, sky: Sky, icon: &'static str) -> Condition {
    condition(text, sky, icon, icon)
}

/// Texto, ícone e família de um código WMO (tabela da documentação da Open-Meteo).
pub fn describe(code: i32) -> Condition {
    match code {
        0 => condition("céu limpo", Sky::Clear, SUN, MOON),
        1 => condition("predominantemente limpo", Sky::Clear, SUN, MOON),
        2 => condition("parcialmente nublado", Sky::PartlyCloudy, PARTLY_DAY, PARTLY_NIGHT),
        3 => same("nublado", Sky::Cloudy, CLOUD),
        45 => same("nevoeiro", Sky::Fog, FOG),
        48 => same("nevoeiro com geada", Sky::Fog, FOG),
        51 => same("garoa fraca", Sky::Rain, DRIZZLE),
        53 => same("garoa moderada", Sky::Rain, DRIZZLE),
        55 => same("garoa forte", Sky::Rain, DRIZZLE),
        56 => same("garoa congelante fraca", Sky::Rain, DRIZZLE),
        57 => same("garoa congelante forte", Sky::Rain, DRIZZLE),
        61 => same("chuva fraca", Sky::Rain, RAIN),
        63 => same("chuva moderada", Sky::Rain, RAIN),
        65 => same("chuva forte", Sky::Rain, RAIN),
        66 => same("chuva congelante fraca", Sky::Rain, SLEET),
        67 => same("chuva congelante forte", Sky::Rain, SLEET),
        71 => same("neve fraca", Sky::Snow, SNOW),
        73 => same("neve moderada", Sky::Snow, SNOW),
        75 => same("neve forte", Sky::Snow, SNOW),
        77 => same("grãos de neve", Sky::Snow, SNOWFLAKE),
        80 => condition("pancadas de chuva fracas", Sky::Rain, SHOWERS_DAY, SHOWERS_NIGHT),
        81 => condition("pancadas de chuva moderadas", Sky::Rain, SHOWERS_DAY, SHOWERS_NIGHT),
        82 => condition("pancadas de chuva fortes", Sky::Rain, SHOWERS_DAY, SHOWERS_NIGHT),
        85 => condition("pancadas de neve fracas", Sky::Snow, SNOW_SHOWERS_DAY, SNOW_SHOWERS_NIGHT),
        86 => condition("pancadas de neve fortes", Sky::Snow, SNOW_SHOWERS_DAY, SNOW_SHOWERS_NIGHT),
        95 => same("trovoada", Sky::Storm, THUNDER),
        96 => same("trovoada com granizo fraco", Sky::Storm, THUNDER),
        99 => same("trovoada com granizo forte", Sky::Storm, THUNDER),
        _ => same("sem informação", Sky::Cloudy, CLOUD),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOWN: [i32; 28] = [
        0, 1, 2, 3, 45, 48, 51, 53, 55, 56, 57, 61, 63, 65, 66, 67, 71, 73, 75, 77, 80, 81, 82, 85, 86, 95, 96, 99,
    ];

    #[test]
    fn clear_sky_has_sun_by_day_and_moon_by_night() {
        let c = describe(0);
        assert_eq!(c.text, "céu limpo");
        assert_eq!(c.sky, Sky::Clear);
        assert_eq!(c.icon(true), "weather_sunny");
        assert_eq!(c.icon(false), "weather_moon");
    }

    #[test]
    fn partly_cloudy_follows_day_and_night() {
        let c = describe(2);
        assert_eq!(c.text, "parcialmente nublado");
        assert_eq!(c.sky, Sky::PartlyCloudy);
        assert_eq!(c.icon(true), "weather_partly_cloudy_day");
        assert_eq!(c.icon(false), "weather_partly_cloudy_night");
    }

    #[test]
    fn maps_each_family() {
        let cases = [
            (1, "predominantemente limpo", Sky::Clear, "weather_sunny"),
            (3, "nublado", Sky::Cloudy, "weather_cloudy"),
            (45, "nevoeiro", Sky::Fog, "weather_fog"),
            (48, "nevoeiro com geada", Sky::Fog, "weather_fog"),
            (53, "garoa moderada", Sky::Rain, "weather_drizzle"),
            (57, "garoa congelante forte", Sky::Rain, "weather_drizzle"),
            (61, "chuva fraca", Sky::Rain, "weather_rain"),
            (65, "chuva forte", Sky::Rain, "weather_rain"),
            (67, "chuva congelante forte", Sky::Rain, "weather_rain_snow"),
            (73, "neve moderada", Sky::Snow, "weather_snow"),
            (77, "grãos de neve", Sky::Snow, "weather_snowflake"),
            (81, "pancadas de chuva moderadas", Sky::Rain, "weather_rain_showers_day"),
            (86, "pancadas de neve fortes", Sky::Snow, "weather_snow_shower_day"),
            (95, "trovoada", Sky::Storm, "weather_thunderstorm"),
            (99, "trovoada com granizo forte", Sky::Storm, "weather_thunderstorm"),
        ];
        for (code, text, sky, icon) in cases {
            let c = describe(code);
            assert_eq!((c.text, c.sky, c.icon(true)), (text, sky, icon), "código {code}");
        }
    }

    #[test]
    fn showers_use_the_night_glyph_after_dark() {
        assert_eq!(describe(80).icon(false), "weather_rain_showers_night");
        assert_eq!(describe(85).icon(false), "weather_snow_shower_night");
        // Sem versão noturna: o mesmo ícone de dia e de noite.
        assert_eq!(describe(63).icon(false), "weather_rain");
    }

    #[test]
    fn unknown_code_falls_back_to_cloudy() {
        let c = describe(42);
        assert_eq!(c.text, "sem informação");
        assert_eq!(c.sky, Sky::Cloudy);
        assert_eq!(c.icon(true), "weather_cloudy");
    }

    #[test]
    fn every_known_code_has_text_and_a_weather_icon() {
        for code in KNOWN {
            let c = describe(code);
            assert_ne!(c.text, "sem informação", "código {code}");
            assert!(!c.text.contains('—'), "código {code}");
            assert_eq!(c.text, c.text.to_lowercase(), "código {code}");
            assert!(c.icon(true).starts_with("weather_"), "código {code}");
            assert!(c.icon(false).starts_with("weather_"), "código {code}");
        }
    }

    /// Os ícones precisam existir no Mosaic.Controls (checkout ao lado).
    #[test]
    fn icons_exist_in_the_controls_checkout() {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../mosaic-controls/qml/Mosaic/Controls/icons"));
        if !dir.exists() {
            return;
        }
        for code in KNOWN {
            let c = describe(code);
            for icon in [c.icon(true), c.icon(false)] {
                assert!(dir.join(format!("{icon}.svg")).exists(), "falta o ícone {icon}");
            }
        }
    }
}
