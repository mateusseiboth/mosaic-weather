//! Elemento QML `Weather`: a tela do lugar em exibição, a lista de lugares e
//! os resultados da busca como JSON, mais as ações (atualizar, escolher,
//! buscar, adicionar, remover, definir padrão, configurações). Rede numa
//! thread de trabalho; o resultado volta para a thread do Qt pela fila.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app_id.h");
        fn set_desktop_file_name(name: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// `View` do lugar em exibição, ou `null`.
        #[qproperty(QString, view_json)]
        /// Lista de `PlaceView`; o primeiro é o padrão.
        #[qproperty(QString, places_json)]
        /// Resultados da última busca (lista de `Place`).
        #[qproperty(QString, results_json)]
        /// Índice do lugar em exibição.
        #[qproperty(i32, selected)]
        #[qproperty(bool, busy)]
        #[qproperty(bool, searching)]
        /// Aviso da última atualização ("" quando deu certo).
        #[qproperty(QString, notice)]
        /// Aviso da última busca.
        #[qproperty(QString, search_notice)]
        #[qproperty(bool, fahrenheit)]
        #[qproperty(bool, meters_per_second)]
        #[qproperty(bool, auto_refresh)]
        type Weather = super::WeatherRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut Weather>);
        #[qinvokable]
        fn select(self: Pin<&mut Weather>, index: i32);
        #[qinvokable]
        fn search(self: Pin<&mut Weather>, query: &QString);
        #[qinvokable]
        fn add_result(self: Pin<&mut Weather>, index: i32);
        #[qinvokable]
        fn remove_place(self: Pin<&mut Weather>, index: i32);
        #[qinvokable]
        fn set_default(self: Pin<&mut Weather>, index: i32);
        #[qinvokable]
        fn apply_settings(self: Pin<&mut Weather>, fahrenheit: bool, meters_per_second: bool, auto_refresh: bool);
    }

    impl cxx_qt::Threading for Weather {}
    impl cxx_qt::Initialize for Weather {}
}

use core::pin::Pin;
use std::sync::mpsc::{self, Receiver, Sender};

use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::QString;
use serde::Serialize;

use crate::clock;
use crate::demo;
use crate::model::{Forecast, Place};
use crate::source::build_source;
use crate::store::{self, Cache, CacheEntry, Config, Paths, Settings};
use crate::units::{TemperatureUnit, WindUnit};
use crate::view;

// Texto de tela: curto, diz o que houve e o que fazer.
const REFRESH_NOTICE: &str = "Não foi possível atualizar. Verifique a conexão.";
const SEARCH_NOTICE: &str = "Não foi possível buscar. Verifique a conexão.";

enum Job {
    Fetch { key: String, place: Place },
    Search { serial: u64, query: String },
}

#[derive(Default)]
pub struct WeatherRust {
    view_json: QString,
    places_json: QString,
    results_json: QString,
    selected: i32,
    busy: bool,
    searching: bool,
    notice: QString,
    search_notice: QString,
    fahrenheit: bool,
    meters_per_second: bool,
    auto_refresh: bool,

    config: Config,
    cache: Cache,
    paths: Paths,
    results: Vec<Place>,
    /// Previsões pedidas e ainda sem resposta.
    pending: usize,
    /// Alguma previsão da rodada atual falhou.
    round_failed: bool,
    /// Número da última busca; respostas de buscas antigas são descartadas.
    serial: u64,
    demo: bool,
    jobs: Option<Sender<Job>>,
}

impl cxx_qt::Initialize for qobject::Weather {
    fn initialize(mut self: Pin<&mut Self>) {
        let demo = std::env::var("MOSAIC_WEATHER_DEMO").as_deref() == Ok("1");
        let paths = Paths::find();
        // Abre com o que está no cache; a atualização vem em segundo plano.
        let (config, cache) = match demo {
            true => demo::build_store(clock::now()),
            false => (store::read_json(&paths.config), store::read_json(&paths.cache)),
        };
        {
            let mut r = self.as_mut().rust_mut();
            r.demo = demo;
            r.paths = paths;
            r.config = config;
            r.cache = cache;
        }
        self.as_mut().sync_settings();
        self.as_mut().set_view_json(QString::from("null"));
        self.as_mut().set_places_json(QString::from("[]"));
        self.as_mut().set_results_json(QString::from("[]"));
        self.as_mut().publish();

        let (tx, rx) = mpsc::channel::<Job>();
        self.as_mut().rust_mut().jobs = Some(tx);
        let qt = self.qt_thread();
        std::thread::spawn(move || run_worker(rx, qt, demo));
        self.as_mut().refresh();
    }
}

/// Thread de trabalho: atende os pedidos um a um e devolve cada resultado à
/// thread do Qt. Termina quando o objeto QML some (o canal fecha).
fn run_worker(rx: Receiver<Job>, qt: CxxQtThread<qobject::Weather>, demo: bool) {
    let source = build_source(demo);
    for job in rx {
        match job {
            Job::Fetch { key, place } => {
                let result = source.find_forecast(&place);
                let _ = qt.queue(move |o| o.on_fetched(key, result));
            }
            Job::Search { serial, query } => {
                let result = source.find_places(&query);
                let _ = qt.queue(move |o| o.on_found(serial, result));
            }
        }
    }
}

fn to_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".to_string())
}

fn to_qml_index(index: usize) -> i32 {
    i32::try_from(index).unwrap_or(0)
}

fn build_fetch(place: &Place) -> Job {
    Job::Fetch { key: place.key(), place: place.clone() }
}

impl qobject::Weather {
    fn selected_index(&self) -> usize {
        usize::try_from(self.selected).unwrap_or(0)
    }

    fn sync_settings(mut self: Pin<&mut Self>) {
        let settings = self.config.settings;
        self.as_mut().set_fahrenheit(settings.temperature == TemperatureUnit::Fahrenheit);
        self.as_mut().set_meters_per_second(settings.wind == WindUnit::Ms);
        self.as_mut().set_auto_refresh(settings.auto_refresh);
    }

    /// Recalcula os JSON que o QML mostra.
    fn publish(mut self: Pin<&mut Self>) {
        let view = view::find_view(&self.config, &self.cache, self.selected_index(), clock::now());
        let places = view::build_place_views(&self.config, &self.cache);
        let (view_json, places_json) = (to_json(&view), to_json(&places));
        self.as_mut().set_view_json(QString::from(&view_json));
        self.as_mut().set_places_json(QString::from(&places_json));
    }

    // ---- Arquivos (nada é gravado no modo demonstração)

    fn save_config(&self) {
        if self.demo {
            return;
        }
        store::write_json(&self.paths.config, &self.config);
    }

    fn save_cache(&self) {
        if self.demo {
            return;
        }
        store::write_json(&self.paths.cache, &self.cache);
        self.save_tile();
    }

    /// Bloco dinâmico do shell: o lugar padrão. Sem lugar, o arquivo some.
    fn save_tile(&self) {
        if self.demo {
            return;
        }
        match store::build_default_tile(&self.config, &self.cache, clock::now()) {
            Some(tile) => store::write_json(&self.paths.tile, &tile),
            None => store::remove_file(&self.paths.tile),
        }
    }

    // ---- Previsões

    fn queue_fetches(mut self: Pin<&mut Self>, jobs: Vec<Job>) {
        let Some(tx) = self.jobs.clone() else { return };
        let sent = jobs.into_iter().map(|job| tx.send(job)).filter(Result::is_ok).count();
        let pending = self.pending + sent;
        self.as_mut().rust_mut().pending = pending;
        self.as_mut().set_busy(pending > 0);
    }

    fn refresh(mut self: Pin<&mut Self>) {
        let jobs: Vec<Job> = self.config.places.iter().map(build_fetch).collect();
        self.as_mut().queue_fetches(jobs);
    }

    fn on_fetched(mut self: Pin<&mut Self>, key: String, result: Result<Forecast, String>) {
        match result {
            Ok(forecast) => self.as_mut().save_forecast(key, forecast),
            Err(error) => {
                eprintln!("mosaic-weather: previsão de {key}: {error}");
                self.as_mut().rust_mut().round_failed = true;
            }
        }
        self.as_mut().finish_fetch();
    }

    fn save_forecast(mut self: Pin<&mut Self>, key: String, forecast: Forecast) {
        let entry = CacheEntry { fetched: clock::now(), forecast };
        self.as_mut().rust_mut().cache.entries.insert(key, entry);
        self.save_cache();
        self.as_mut().publish();
    }

    /// Fim de uma previsão; no fim da rodada, avisa se alguma falhou.
    fn finish_fetch(mut self: Pin<&mut Self>) {
        let pending = self.pending.saturating_sub(1);
        self.as_mut().rust_mut().pending = pending;
        self.as_mut().set_busy(pending > 0);
        if pending > 0 {
            return;
        }
        let notice = match self.round_failed {
            true => REFRESH_NOTICE,
            false => "",
        };
        self.as_mut().rust_mut().round_failed = false;
        self.as_mut().set_notice(QString::from(notice));
    }

    // ---- Lugares

    fn select(mut self: Pin<&mut Self>, index: i32) {
        let Some(place) = usize::try_from(index).ok().and_then(|i| self.config.places.get(i)).cloned() else {
            return;
        };
        self.as_mut().set_selected(index);
        self.as_mut().publish();
        if self.cache.entries.contains_key(&place.key()) {
            return;
        }
        self.as_mut().queue_fetches(vec![build_fetch(&place)]);
    }

    fn add_result(mut self: Pin<&mut Self>, index: i32) {
        let Some(place) = usize::try_from(index).ok().and_then(|i| self.results.get(i)).cloned() else {
            return;
        };
        let position = self.as_mut().rust_mut().config.add(place.clone());
        self.save_config();
        self.as_mut().set_selected(to_qml_index(position));
        self.as_mut().publish();
        self.as_mut().queue_fetches(vec![build_fetch(&place)]);
    }

    fn remove_place(mut self: Pin<&mut Self>, index: i32) {
        let Ok(removed) = usize::try_from(index) else { return };
        let selected = self.selected_index();
        {
            let mut r = self.as_mut().rust_mut();
            r.config.remove(removed);
            let places = r.config.places.clone();
            r.cache.retain_places(&places);
        }
        let remaining = self.config.places.len();
        self.as_mut().set_selected(to_qml_index(store::follow_removal(selected, removed, remaining)));
        self.save_config();
        self.save_cache();
        self.as_mut().publish();
    }

    fn set_default(mut self: Pin<&mut Self>, index: i32) {
        let Some(promoted) = usize::try_from(index).ok().filter(|i| *i < self.config.places.len()) else {
            return;
        };
        let selected = self.selected_index();
        self.as_mut().rust_mut().config.set_default(promoted);
        self.as_mut().set_selected(to_qml_index(store::follow_default(selected, promoted)));
        self.save_config();
        self.save_tile();
        self.as_mut().publish();
    }

    // ---- Busca

    fn search(mut self: Pin<&mut Self>, query: &QString) {
        let query = query.to_string().trim().to_string();
        let serial = self.serial + 1;
        self.as_mut().rust_mut().serial = serial;
        self.as_mut().set_search_notice(QString::from(""));
        if query.is_empty() {
            self.as_mut().set_searching(false);
            self.as_mut().show_results(Vec::new());
            return;
        }
        self.as_mut().set_searching(true);
        if let Some(tx) = &self.jobs {
            let _ = tx.send(Job::Search { serial, query });
        }
    }

    fn on_found(mut self: Pin<&mut Self>, serial: u64, result: Result<Vec<Place>, String>) {
        if serial != self.serial {
            return;
        }
        self.as_mut().set_searching(false);
        match result {
            Ok(places) => self.as_mut().show_results(places),
            Err(error) => {
                eprintln!("mosaic-weather: busca: {error}");
                self.as_mut().show_results(Vec::new());
                self.as_mut().set_search_notice(QString::from(SEARCH_NOTICE));
            }
        }
    }

    fn show_results(mut self: Pin<&mut Self>, places: Vec<Place>) {
        let json = to_json(&places);
        self.as_mut().rust_mut().results = places;
        self.as_mut().set_results_json(QString::from(&json));
    }

    // ---- Configurações

    fn apply_settings(mut self: Pin<&mut Self>, fahrenheit: bool, meters_per_second: bool, auto_refresh: bool) {
        self.as_mut().rust_mut().config.settings = Settings::from_flags(fahrenheit, meters_per_second, auto_refresh);
        self.save_config();
        // A unidade de temperatura também vale para o bloco do shell.
        self.save_tile();
        self.as_mut().sync_settings();
        self.as_mut().publish();
    }
}
