import QtQuick
import Mosaic.Controls

// "agora": temperatura enorme em fonte Light, condição, máxima e mínima e os
// detalhes do momento, com a hora da última atualização.
PivotItem {
    id: section
    header: "agora"

    property var view: null
    property bool hasPlaces: false
    property string notice

    // "atualizado às 14:32", ou com a data quando não é de hoje.
    function formatUpdated(seconds) {
        const d = new Date(seconds * 1000)
        const time = Qt.formatTime(d, "HH:mm")
        if (d.toDateString() === new Date().toDateString()) return "atualizado às " + time
        return "atualizado em " + Qt.formatDate(d, "dd/MM") + " às " + time
    }

    // Sem previsão ainda: o que fazer.
    Label {
        visible: !section.view
        x: Theme.pageMargin
        y: Theme.margin
        width: parent.width - Theme.pageMargin * 2
        textStyle: "mediumLarge"
        text: !section.hasPlaces ? "Adicione uma cidade para ver o clima."
            : section.notice.length > 0 ? section.notice
            : "Carregando a previsão…"
    }

    Flickable {
        id: flick
        anchors.fill: parent
        visible: !!section.view
        contentHeight: column.height + Theme.margin * 2
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        flickableDirection: Flickable.VerticalFlick

        Column {
            id: column
            x: Theme.pageMargin
            width: flick.width - Theme.pageMargin * 2

            Item {
                width: parent.width
                height: temperature.height

                Text {
                    id: temperature
                    x: -6
                    text: section.view ? section.view.temperature : ""
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: 144
                    font.weight: Font.Light
                }
                Icon {
                    anchors.left: temperature.right
                    anchors.leftMargin: Theme.margin
                    anchors.verticalCenter: temperature.verticalCenter
                    name: section.view ? section.view.icon : ""
                    size: 76
                }
            }

            Label {
                width: parent.width
                text: section.view ? section.view.condition : ""
                textStyle: "large"
            }
            Text {
                text: section.view ? "máx " + section.view.high + "   mín " + section.view.low : ""
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontMediumLarge
            }

            Item { width: 1; height: Theme.margin * 2 }

            DetailRow { label: "sensação térmica"; value: section.view ? section.view.feels : "" }
            DetailRow { label: "vento"; value: section.view ? section.view.wind : "" }
            DetailRow { label: "umidade"; value: section.view ? section.view.humidity : "" }
            DetailRow { label: "visibilidade"; value: section.view ? section.view.visibility : "" }
            DetailRow { label: "pressão"; value: section.view ? section.view.pressure : "" }

            Item { width: 1; height: Theme.margin * 2 }

            Label {
                width: parent.width
                text: section.view ? section.formatUpdated(section.view.fetched) : ""
                textStyle: "subtle"
            }
            Label {
                width: parent.width
                visible: section.notice.length > 0
                text: section.notice
                textStyle: "subtle"
            }
        }
    }
}
