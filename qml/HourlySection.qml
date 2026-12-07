import QtQuick
import Mosaic.Controls

// "por hora": as próximas 24 horas, a partir da hora em curso.
PivotItem {
    id: section
    header: "por hora"

    property var view: null

    ListView {
        anchors.fill: parent
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: section.view ? section.view.hours : []

        delegate: Item {
            id: row
            required property var modelData

            width: ListView.view.width
            height: 56

            Item {
                x: Theme.pageMargin
                width: row.width - Theme.pageMargin * 2
                height: row.height

                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: row.modelData.hour
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMediumLarge
                }
                Icon {
                    x: parent.width * 0.24
                    anchors.verticalCenter: parent.verticalCenter
                    name: row.modelData.icon
                    size: 30
                }
                Text {
                    id: temperatureText
                    x: parent.width * 0.38
                    anchors.verticalCenter: parent.verticalCenter
                    text: row.modelData.temperature
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontLarge
                }
                Text {
                    anchors.left: parent.left
                    anchors.leftMargin: parent.width * 0.54
                    anchors.right: rain.left
                    anchors.rightMargin: Theme.margin
                    anchors.verticalCenter: parent.verticalCenter
                    text: row.modelData.condition
                    elide: Text.ElideRight
                    color: Theme.subtle
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontSmall
                }
                Row {
                    id: rain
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
        }
    }
}
