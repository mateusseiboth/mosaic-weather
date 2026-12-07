import QtQuick
import Mosaic.Controls

// Uma linha "rótulo  valor" dos detalhes (sensação térmica, vento...).
Item {
    id: row

    property string label
    property string value

    width: parent ? parent.width : 0
    height: 34

    Text {
        anchors.left: parent.left
        anchors.right: valueText.left
        anchors.rightMargin: Theme.margin
        anchors.verticalCenter: parent.verticalCenter
        text: row.label
        elide: Text.ElideRight
        color: Theme.subtle
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontMedium
    }
    Text {
        id: valueText
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        text: row.value
        color: Theme.foreground
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontMedium
    }
}
