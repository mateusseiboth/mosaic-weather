//! Cor do fundo do panorama conforme o céu e a hora: um degradê vertical
//! (sem fotos). Céu limpo azul, nublado cinza, chuva cinza-azulado, noite escura.

use serde::Serialize;

use crate::wmo::Sky;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Backdrop {
    pub top: &'static str,
    pub bottom: &'static str,
}

const fn backdrop(top: &'static str, bottom: &'static str) -> Backdrop {
    Backdrop { top, bottom }
}

const CLEAR_DAY: Backdrop = backdrop("#1565c0", "#4a9fe0");
const PARTLY_DAY: Backdrop = backdrop("#2f6fa8", "#7aa6cc");
const CLOUDY_DAY: Backdrop = backdrop("#5f6770", "#8b939b");
const FOG_DAY: Backdrop = backdrop("#767b80", "#a3a8ad");
const RAIN_DAY: Backdrop = backdrop("#435a6b", "#6f8494");
const STORM_DAY: Backdrop = backdrop("#2e3742", "#545f6c");
const SNOW_DAY: Backdrop = backdrop("#7f93a8", "#b9c6d3");

const CLEAR_NIGHT: Backdrop = backdrop("#061027", "#182a4d");
const CLOUDY_NIGHT: Backdrop = backdrop("#121418", "#2b2f36");
const RAIN_NIGHT: Backdrop = backdrop("#0c141d", "#233242");
const STORM_NIGHT: Backdrop = backdrop("#07080c", "#1d232d");
const SNOW_NIGHT: Backdrop = backdrop("#18202c", "#36465a");

pub fn find_backdrop(sky: Sky, is_day: bool) -> Backdrop {
    match (sky, is_day) {
        (Sky::Clear, true) => CLEAR_DAY,
        (Sky::PartlyCloudy, true) => PARTLY_DAY,
        (Sky::Cloudy, true) => CLOUDY_DAY,
        (Sky::Fog, true) => FOG_DAY,
        (Sky::Rain, true) => RAIN_DAY,
        (Sky::Storm, true) => STORM_DAY,
        (Sky::Snow, true) => SNOW_DAY,
        (Sky::Clear | Sky::PartlyCloudy, false) => CLEAR_NIGHT,
        (Sky::Cloudy | Sky::Fog, false) => CLOUDY_NIGHT,
        (Sky::Rain, false) => RAIN_NIGHT,
        (Sky::Storm, false) => STORM_NIGHT,
        (Sky::Snow, false) => SNOW_NIGHT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKIES: [Sky; 7] = [Sky::Clear, Sky::PartlyCloudy, Sky::Cloudy, Sky::Fog, Sky::Rain, Sky::Storm, Sky::Snow];

    fn rgb(hex: &str) -> (i32, i32, i32) {
        let channel = |i: usize| i32::from_str_radix(&hex[i..i + 2], 16).unwrap();
        (channel(1), channel(3), channel(5))
    }

    fn luminance(hex: &str) -> f64 {
        let (r, g, b) = rgb(hex);
        0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b)
    }

    fn spread(hex: &str) -> i32 {
        let (r, g, b) = rgb(hex);
        r.max(g).max(b) - r.min(g).min(b)
    }

    #[test]
    fn colors_are_hex_rgb() {
        for sky in SKIES {
            for is_day in [true, false] {
                let b = find_backdrop(sky, is_day);
                for hex in [b.top, b.bottom] {
                    assert_eq!(hex.len(), 7, "{hex}");
                    assert!(hex.starts_with('#'), "{hex}");
                    assert!(hex[1..].chars().all(|c| c.is_ascii_hexdigit()), "{hex}");
                }
            }
        }
    }

    #[test]
    fn clear_day_is_blue() {
        for sky in [Sky::Clear, Sky::PartlyCloudy] {
            let b = find_backdrop(sky, true);
            for hex in [b.top, b.bottom] {
                let (r, g, bl) = rgb(hex);
                assert!(bl > r && bl > g, "{sky:?} {hex}");
            }
        }
    }

    #[test]
    fn cloudy_and_fog_by_day_are_grey() {
        for sky in [Sky::Cloudy, Sky::Fog] {
            let b = find_backdrop(sky, true);
            assert!(spread(b.top) <= 20, "{sky:?} {}", b.top);
            assert!(spread(b.bottom) <= 20, "{sky:?} {}", b.bottom);
        }
    }

    #[test]
    fn rain_by_day_is_bluish_grey() {
        let b = find_backdrop(Sky::Rain, true);
        for hex in [b.top, b.bottom] {
            let (r, _, bl) = rgb(hex);
            assert!(spread(hex) < 50, "{hex}");
            assert!(bl > r, "{hex}");
        }
    }

    #[test]
    fn night_is_dark_and_darker_than_day() {
        for sky in SKIES {
            let day = find_backdrop(sky, true);
            let night = find_backdrop(sky, false);
            assert!(luminance(night.top) < 40.0, "{sky:?} {}", night.top);
            assert!(luminance(night.top) < luminance(day.top), "{sky:?}");
            assert!(luminance(night.bottom) < luminance(day.bottom), "{sky:?}");
        }
    }

    #[test]
    fn serializes_for_qml() {
        let json = serde_json::to_string(&find_backdrop(Sky::Clear, true)).unwrap();
        assert!(json.starts_with("{\"top\":\"#"), "{json}");
        assert!(json.contains(",\"bottom\":\"#"), "{json}");
    }
}
