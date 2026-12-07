# mosaic-weather

The weather app ("Clima") of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile: a panorama-style pivot over a background in the colour of the current weather, the city name as the title, and the forecast from [Open-Meteo](https://open-meteo.com/) (free, no API key).

Screenshots can be generated with demo data: `MOSAIC_WEATHER_DEMO=1 cargo run -- --screenshots=docs/screenshots`.

| Agora | Previsão diária | Por hora | Lugares |
|---|---|---|---|
| ![Agora](docs/screenshots/now.png) | ![Previsão diária](docs/screenshots/daily.png) | ![Por hora](docs/screenshots/hourly.png) | ![Lugares](docs/screenshots/places.png) |

(Screenshots use demo data: `MOSAIC_WEATHER_DEMO=1 cargo run -- --screenshots=docs/screenshots`.)

## What works

- **agora**: the current temperature in a huge light font, condition ("parcialmente nublado"), today's high and low, feels-like, wind (speed and compass point), humidity, visibility, pressure and "atualizado às 14:32".
- **previsão diária**: 10 days with weekday, date, icon, high/low and chance of rain. Tap a day to open its details (condition, precipitation, maximum wind, UV index, sunrise and sunset).
- **por hora**: the next 24 hours, from the current hour.
- **lugares favoritos**: saved cities with their temperature right now. Tap to show one; press and hold for "definir como padrão" and "remover". The default place is the first in the list and is the one the Start tile shows.
- App bar: "atualizar", "lugares", "adicionar" (search a city by name, geocoded by Open-Meteo) and the "configurações" menu item: °C or °F, km/h or m/s, and automatic refresh (every 30 minutes while the app is open).
- Background: a vertical gradient chosen from the condition and day/night (blue for a clear sky, grey for clouds and fog, bluish grey for rain, darker for storms, dark at night). No photos.

All times on screen (hours, sunrise, sunset, weekday) are in the city's own time zone; "atualizado às" uses the phone's clock.

Current location through GeoClue is **not** implemented yet: places are added by name. (It would fit as a "localização atual" entry at the top of the favourites, asking `org.freedesktop.GeoClue2` on the system bus for one fix.)

## How it works

- Rust (`cxx-qt`) exposes a `Weather` QML element (`Mosaic.Weather`). Everything shown is computed in Rust and handed to QML as JSON with the texts already formatted; QML only lays it out.
- Network calls run on a worker thread with [`ureq`](https://crates.io/crates/ureq) (rustls): `https://api.open-meteo.com/v1/forecast` (current, hourly and daily fields, `timezone=auto`, `timeformat=unixtime`, always in °C and km/h; unit conversion happens on display) and `https://geocoding-api.open-meteo.com/v1/search` (`language=pt`).
- WMO weather codes are mapped to Portuguese texts and to icons from Mosaic.Controls (`weather_sunny`, `weather_moon`, `weather_partly_cloudy_day/night`, `weather_cloudy`, `weather_fog`, `weather_drizzle`, `weather_rain`, `weather_rain_showers_day/night`, `weather_rain_snow`, `weather_snow`, `weather_snowflake`, `weather_snow_shower_day/night`, `weather_thunderstorm`; Fluent UI System Icons, MIT).
- The app opens with the cached forecast and refreshes every saved place in the background.

### Files

| Path | Contents |
|---|---|
| `$XDG_CONFIG_HOME/mosaic/weather.json` (default `~/.config/mosaic/weather.json`) | Saved places (the first is the default) and settings |
| `$XDG_CACHE_HOME/mosaic/weather.json` (default `~/.cache/mosaic/weather.json`) | Last forecast of each place, keyed by `latitude,longitude` with two decimals |
| `$XDG_CACHE_HOME/mosaic/weather-tile.json` | Summary of the default place for the Start tile (below) |

Files are written to a `.tmp` file and renamed, so a reader never sees half a file. Demo mode writes nothing.

### Start tile contract (`weather-tile.json`)

Written after every successful refresh of the default place, and again when the default place or the temperature unit changes. Removed when there are no saved places.

```json
{
  "city": "Campo Grande",
  "temp": 27,
  "condition": "parcialmente nublado",
  "icon": "weather_partly_cloudy_day",
  "high": 31,
  "low": 19,
  "updated": 1796588000
}
```

| Key | Type | Meaning |
|---|---|---|
| `city` | string | Name of the default place |
| `temp` | integer | Current temperature, rounded, in the unit chosen in the app (°C or °F) |
| `condition` | string | Condition in Portuguese, lower case |
| `icon` | string | Mosaic.Controls icon name (day or night glyph as of the update) |
| `high`, `low` | integer | Today's high and low in the same unit (the current temperature when the cached forecast no longer covers today) |
| `updated` | integer | Unix time (seconds) the forecast was received |

The shell (`StartScreen.qml`) reads it from `GenericCacheLocation/mosaic/weather-tile.json` every minute.

Part of Mosaic: see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell), [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls), [mosaic-settings](https://github.com/mateusseiboth/mosaic-settings) and [mosaic-greeter](https://github.com/mateusseiboth/mosaic-greeter).

## Building

Needs Rust, Qt 6 (Base, Declarative) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository:

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-weather
cd mosaic-weather
cargo run                          # real forecast from Open-Meteo
MOSAIC_WEATHER_DEMO=1 cargo run    # made-up places and forecasts, no network, nothing saved
cargo test                         # parsing, WMO codes, units, URLs, backgrounds, cache and tile
```

Install `target/release/mosaic-weather` in `PATH` and `dist/org.mosaic.Weather.desktop` in `/usr/share/applications`.

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation. Weather data by [Open-Meteo](https://open-meteo.com/) (CC BY 4.0).

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
