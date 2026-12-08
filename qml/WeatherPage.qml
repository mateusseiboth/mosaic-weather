import QtQuick
import Mosaic.Controls

// CLIMA: fundo em degradê na cor do tempo, o nome da cidade como título e o
// pivô agora | previsão diária | por hora | lugares favoritos.
Page {
    id: page

    property var weather
    property alias pivot: pivot
    property alias placeMenu: placeMenu
    readonly property var view: weather ? JSON.parse(weather.viewJson || "null") : null
    readonly property var places: weather ? JSON.parse(weather.placesJson || "[]") : []
    readonly property var place: weather ? (places[weather.selected] || null) : null

    function openSearch() { page.stack.push(Qt.resolvedUrl("SearchPage.qml"), { weather: page.weather, home: page }) }
    function openSettings() { page.stack.push(Qt.resolvedUrl("SettingsPage.qml"), { weather: page.weather }) }
    function showPlace(index) {
        page.weather.select(index)
        pivot.goTo(0)
    }
    function expandDay(index) { daily.expanded = index }

    // No tema claro o céu fica esmaecido em branco, para o texto escuro do
    // tema continuar legível por cima.
    function themed(sky) { return Theme.light ? Qt.tint(sky, "#b3ffffff") : sky }

    Rectangle {
        id: backdrop
        anchors.fill: parent
        property color topColor: page.view ? page.themed(page.view.backdrop.top) : Theme.background
        property color bottomColor: page.view ? page.themed(page.view.backdrop.bottom) : Theme.background
        Behavior on topColor { ColorAnimation { duration: Theme.durationNormal * 3 } }
        Behavior on bottomColor { ColorAnimation { duration: Theme.durationNormal * 3 } }
        gradient: Gradient {
            GradientStop { position: 0; color: backdrop.topColor }
            GradientStop { position: 1; color: backdrop.bottomColor }
        }
    }

    // Atualizando: os pontinhos correndo no topo.
    ProgressBar {
        anchors { left: parent.left; right: parent.right; top: parent.top }
        z: 2
        indeterminate: true
        visible: !!page.weather && page.weather.busy
    }

    Pivot {
        id: pivot
        anchors { fill: parent; bottomMargin: 64.8 }
        title: page.place ? page.place.name : "Clima"

        NowSection {
            view: page.view
            hasPlaces: page.places.length > 0
            notice: page.weather ? page.weather.notice : ""
        }
        DailySection {
            id: daily
            view: page.view
        }
        HourlySection {
            view: page.view
        }
        PlacesSection {
            places: page.places
            onPicked: (index) => page.showPlace(index)
            onMenuRequested: (index, item) => placeMenu.openFor(index, item.mapToItem(page, 0, item.height).y)
        }
    }

    AppBar {
        // Translúcida sobre o céu.
        color: Theme.light ? "#ccdddddd" : "#cc000000"
        buttons: [
            AppBarButton {
                icon: "arrow_sync"
                text: "atualizar"
                enabled: page.places.length > 0 && !(page.weather && page.weather.busy)
                onClicked: page.weather.refresh()
            },
            AppBarButton { icon: "star"; text: "lugares"; onClicked: pivot.goTo(3) },
            AppBarButton { icon: "add"; text: "adicionar"; onClicked: page.openSearch() }
        ]
        menuItems: [
            AppBarMenuItem { text: "configurações"; onTriggered: page.openSettings() }
        ]
    }

    PlaceMenu {
        id: placeMenu
        onDefaultRequested: (index) => page.weather.setDefault(index)
        onRemoveRequested: (index) => page.weather.removePlace(index)
    }
}
