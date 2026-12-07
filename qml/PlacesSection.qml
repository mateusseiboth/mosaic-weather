import QtQuick
import Mosaic.Controls

// "lugares favoritos": as cidades salvas com a temperatura de agora. Tocar
// mostra o lugar; tocar e segurar abre o menu (padrão, remover).
PivotItem {
    id: section
    header: "lugares favoritos"

    property var places: []
    signal picked(int index)
    signal menuRequested(int index, var item)

    Label {
        visible: section.places.length === 0
        x: Theme.pageMargin
        y: Theme.margin
        width: parent.width - Theme.pageMargin * 2
        text: "Nenhum lugar salvo. Toque em adicionar para buscar uma cidade."
        textStyle: "subtle"
    }

    ListView {
        anchors.fill: parent
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        spacing: 6
        model: section.places

        delegate: Tilt {
            id: row
            required property var modelData
            required property int index

            width: ListView.view.width
            height: 72
            onClicked: section.picked(index)
            onPressAndHold: section.menuRequested(index, row)

            Column {
                anchors.left: parent.left
                anchors.leftMargin: Theme.pageMargin
                anchors.right: current.left
                anchors.rightMargin: Theme.margin
                anchors.verticalCenter: parent.verticalCenter

                Text {
                    width: parent.width
                    text: row.modelData.name
                    elide: Text.ElideRight
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontLarge
                }
                Text {
                    width: parent.width
                    text: row.modelData.is_default ? "padrão" : row.modelData.region
                    elide: Text.ElideRight
                    color: row.modelData.is_default ? Theme.accent : Theme.subtle
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontSmall
                }
            }

            Row {
                id: current
                anchors.right: parent.right
                anchors.rightMargin: Theme.pageMargin
                anchors.verticalCenter: parent.verticalCenter
                spacing: Theme.margin
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: row.modelData.icon.length > 0
                    name: row.modelData.icon
                    size: 32
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: row.modelData.temperature
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontExtraLarge
                    font.weight: Font.Light
                }
            }
        }
    }
}
