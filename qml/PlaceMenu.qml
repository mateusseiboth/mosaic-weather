import QtQuick
import Mosaic.Controls

// Menu de contexto de um lugar (tocar e segurar), como no telefone: painel
// na cor do texto (claro no tema escuro, escuro no claro) logo abaixo do
// item, o resto da tela escurecido.
Item {
    id: menu

    property int index: -1
    property bool open: false
    property real anchorY: 0
    readonly property bool isDefault: index === 0

    signal defaultRequested(int index)
    signal removeRequested(int index)

    function openFor(i, y) {
        index = i
        anchorY = y
        open = true
    }
    function choose(action) {
        open = false
        action(index)
    }

    anchors.fill: parent
    z: 50
    visible: opacity > 0
    opacity: open ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: Theme.durationFast } }

    // Voltar fecha o menu; fechado, a tecla segue para a pilha de páginas.
    Keys.onBackPressed: (e) => { e.accepted = open; open = false }
    Keys.onEscapePressed: (e) => { e.accepted = open; open = false }
    onOpenChanged: if (open) forceActiveFocus()

    Rectangle {
        anchors.fill: parent
        color: "#99000000"
        MouseArea { anchors.fill: parent; onClicked: menu.open = false }
    }

    Rectangle {
        id: panel
        width: parent.width
        height: items.height + Theme.margin * 2
        y: Math.max(0, Math.min(menu.anchorY, menu.height - height - 64.8))
        color: Theme.foreground
        MouseArea { anchors.fill: parent }

        Column {
            id: items
            x: Theme.pageMargin
            y: Theme.margin
            width: parent.width - Theme.pageMargin * 2

            Tilt {
                width: parent.width
                height: 48
                visible: !menu.isDefault
                onClicked: menu.choose(i => menu.defaultRequested(i))
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: "definir como padrão"
                    color: Theme.background
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMediumLarge
                }
            }
            Tilt {
                width: parent.width
                height: 48
                onClicked: menu.choose(i => menu.removeRequested(i))
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: "remover"
                    color: Theme.background
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMediumLarge
                }
            }
        }
    }
}
