import QtQuick
import Mosaic.Controls

// Configurações: unidade de temperatura, velocidade do vento e atualização automática.
Page {
    id: page

    property var weather

    function apply() {
        weather.applySettings(temperatureGroup.value === 1, windGroup.value === 1, weather.autoRefresh)
    }

    // Grupos dos botões de opção: 0 = °C / km/h, 1 = °F / m/s.
    QtObject {
        id: temperatureGroup
        property int value: page.weather && page.weather.fahrenheit ? 1 : 0
        onValueChanged: page.apply()
    }
    QtObject {
        id: windGroup
        property int value: page.weather && page.weather.metersPerSecond ? 1 : 0
        onValueChanged: page.apply()
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin; text: "Clima"; textStyle: "title" }
    Label {
        id: header
        x: Theme.pageMargin - 2
        anchors.top: title.bottom
        anchors.topMargin: -4
        text: "configurações"
        textStyle: "huge"
    }

    Flickable {
        id: flick
        anchors { top: header.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + Theme.margin * 2
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: column
            x: Theme.pageMargin
            width: flick.width - Theme.pageMargin * 2
            spacing: 4

            Label { text: "temperatura"; textStyle: "subtle" }
            RadioButton { text: "Celsius (°C)"; group: temperatureGroup; value: 0 }
            RadioButton { text: "Fahrenheit (°F)"; group: temperatureGroup; value: 1 }

            Item { width: 1; height: Theme.margin }

            Label { text: "velocidade do vento"; textStyle: "subtle" }
            RadioButton { text: "km/h"; group: windGroup; value: 0 }
            RadioButton { text: "m/s"; group: windGroup; value: 1 }

            Item { width: 1; height: Theme.margin }

            ToggleSwitch {
                width: parent.width
                header: "atualizar automaticamente"
                checked: !!page.weather && page.weather.autoRefresh
                autoToggle: false
                onToggled: page.weather.applySettings(temperatureGroup.value === 1, windGroup.value === 1, !page.weather.autoRefresh)
            }
            Label {
                width: parent.width
                text: "A cada 30 minutos, com o app aberto."
                textStyle: "subtle"
            }
        }
    }
}
