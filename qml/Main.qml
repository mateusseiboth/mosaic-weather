import QtQuick
import QtQuick.Window
import Mosaic.Controls
import Mosaic.Weather

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Clima"

    Weather { id: weather }

    PageStack {
        id: stack
        anchors.fill: parent
        anchors.topMargin: Qt.platform.pluginName === "wayland" ? 0 : 26
        Component.onCompleted: push(Qt.resolvedUrl("WeatherPage.qml"), { weather: weather })
    }

    // "atualizar automaticamente": a cada 30 minutos enquanto o app está aberto.
    Timer {
        interval: 30 * 60 * 1000
        repeat: true
        running: weather.autoRefresh
        onTriggered: weather.refresh()
    }

    // Desenvolvimento: `--screenshots=<dir>` salva agora, previsão diária,
    // por hora, lugares (e o menu de um lugar), configurações e a busca.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1300
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const home = () => stack.get(0)
            const steps = [
                () => save("now"),
                () => { home().pivot.goTo(1); home().expandDay(1) },
                () => save("daily"),
                () => home().pivot.goTo(2),
                () => save("hourly"),
                () => home().pivot.goTo(3),
                () => save("places"),
                () => home().placeMenu.openFor(1, 260),
                () => save("placemenu"),
                () => { home().placeMenu.open = false },
                () => stack.push(Qt.resolvedUrl("SettingsPage.qml"), { weather: weather }),
                () => save("settings"),
                () => { stack.pop(); stack.push(Qt.resolvedUrl("SearchPage.qml"), { weather: weather }) },
                () => stack.currentItem.searchFor("são"),
                () => save("search"),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}
