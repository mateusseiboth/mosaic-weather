use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let files = [
        "qml/Main.qml",
        "qml/WeatherPage.qml",
        "qml/NowSection.qml",
        "qml/DailySection.qml",
        "qml/HourlySection.qml",
        "qml/PlacesSection.qml",
        "qml/PlaceMenu.qml",
        "qml/DetailRow.qml",
        "qml/SearchPage.qml",
        "qml/SettingsPage.qml",
    ]
    .map(QmlFile::from);
    CxxQtBuilder::new_qml_module(QmlModule::new("Mosaic.Weather").qml_files(files))
        .qt_module("Quick")
        .include_dir("include")
        .file("src/bridge.rs")
        .build();
}
