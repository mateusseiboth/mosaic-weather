import QtQuick
import Mosaic.Controls

// Adicionar lugar: busca a cidade pelo nome (geocodificação) e salva a escolhida.
Page {
    id: page

    property var weather
    property var home: null
    property bool searched: false
    readonly property var results: weather ? JSON.parse(weather.resultsJson || "[]") : []

    Component.onCompleted: if (weather) weather.search("")

    function find() {
        searched = query.text.trim().length > 0
        weather.search(query.text)
    }
    function searchFor(text) {
        query.text = text
        find()
    }
    function add(index) {
        weather.addResult(index)
        if (home) home.pivot.goTo(0)
        page.stack.pop()
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin; text: "Clima"; textStyle: "title" }
    Label {
        id: header
        x: Theme.pageMargin - 2
        anchors.top: title.bottom
        anchors.topMargin: -4
        text: "adicionar"
        textStyle: "huge"
    }

    TextBox {
        id: query
        anchors { top: header.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; leftMargin: Theme.pageMargin; rightMargin: Theme.pageMargin }
        placeholder: "nome da cidade"
        inputMethodHints: Qt.ImhNoPredictiveText
        onAccepted: page.find()
        onTextChanged: typing.restart()
    }

    // Busca enquanto digita, depois de uma pausa.
    Timer {
        id: typing
        interval: 600
        onTriggered: if (query.text.trim().length >= 2) page.find()
    }

    ProgressBar {
        id: progress
        anchors { top: query.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right }
        indeterminate: true
        visible: !!page.weather && page.weather.searching
    }

    Label {
        id: message
        anchors { top: progress.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; leftMargin: Theme.pageMargin; rightMargin: Theme.pageMargin }
        textStyle: "subtle"
        visible: text.length > 0
        text: !page.weather || page.weather.searching ? ""
            : page.weather.searchNotice.length > 0 ? page.weather.searchNotice
            : page.searched && page.results.length === 0 ? "Nenhuma cidade encontrada."
            : ""
    }

    ListView {
        anchors { top: message.visible ? message.bottom : progress.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: parent.bottom }
        clip: true
        spacing: 6
        model: page.results

        delegate: Tilt {
            id: row
            required property var modelData
            required property int index

            width: ListView.view.width
            height: column.height + 12
            onClicked: page.add(index)

            Column {
                id: column
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                Text {
                    width: parent.width
                    text: row.modelData.name
                    elide: Text.ElideRight
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMediumLarge
                }
                Text {
                    width: parent.width
                    visible: text.length > 0
                    text: row.modelData.region
                    elide: Text.ElideRight
                    color: Theme.subtle
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontSmall
                }
            }
        }
    }
}
