import QtQuick
import Mosaic.Controls

// "previsão diária": 10 dias com dia da semana, ícone, máxima e mínima e
// chance de chuva. Tocar num dia abre os detalhes dele.
PivotItem {
    id: section
    header: "previsão diária"

    property var view: null
    property int expanded: -1

    ListView {
        anchors.fill: parent
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: section.view ? section.view.days : []

        delegate: Tilt {
            id: row
            required property var modelData
            required property int index
            readonly property bool isOpen: section.expanded === index

            width: ListView.view.width
            height: summary.height + (isOpen ? details.height + Theme.margin : 0)
            clip: true
            maxAngle: 4
            onClicked: section.expanded = isOpen ? -1 : index
            Behavior on height { NumberAnimation { duration: Theme.durationNormal; easing.type: Easing.OutCubic } }

            Item {
                id: summary
                x: Theme.pageMargin
                width: row.width - Theme.pageMargin * 2
                height: 64

                Column {
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width * 0.36
                    Text {
                        width: parent.width
                        text: row.modelData.weekday
                        elide: Text.ElideRight
                        color: Theme.foreground
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontMediumLarge
                    }
                    Text {
                        text: row.modelData.date
                        color: Theme.subtle
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontSmall
                    }
                }
                Icon {
                    x: parent.width * 0.38
                    anchors.verticalCenter: parent.verticalCenter
                    name: row.modelData.icon
                    size: 36
                }
                Row {
                    x: parent.width * 0.55
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: Theme.margin
                    Text {
                        text: row.modelData.high
                        color: Theme.foreground
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontLarge
                    }
                    Text {
                        text: row.modelData.low
                        color: Theme.subtle
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontLarge
                    }
                }
                Row {
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 4
                    Icon {
                        anchors.verticalCenter: parent.verticalCenter
                        name: "drop"
                        size: 14
                        opacity: 0.7
                    }
                    Text {
                        text: row.modelData.rain
                        color: Theme.subtle
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontSmall
                    }
                }
            }

            Column {
                id: details
                anchors.top: summary.bottom
                x: Theme.pageMargin
                width: summary.width
                opacity: row.isOpen ? 1 : 0
                Behavior on opacity { NumberAnimation { duration: Theme.durationNormal } }

                Label {
                    width: parent.width
                    text: row.modelData.condition
                    textStyle: "mediumLarge"
                }
                DetailRow { label: "chance de chuva"; value: row.modelData.rain }
                DetailRow { label: "precipitação"; value: row.modelData.precipitation }
                DetailRow { label: "vento máximo"; value: row.modelData.wind }
                DetailRow { label: "índice UV"; value: row.modelData.uv }
                DetailRow { label: "nascer do sol"; value: row.modelData.sunrise }
                DetailRow { label: "pôr do sol"; value: row.modelData.sunset }
            }
        }
    }
}
