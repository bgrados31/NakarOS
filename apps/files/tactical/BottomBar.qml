import QtQuick
import Nakar.Parts
import ".."
import "../Menus.js" as Menus

// Bottom bar: search input (typing a name jumps to it), search filters while searching, and item count.
Item {
    id: bar
    required property var app
    readonly property alias input: field.input
    Connections { target: bar.app; function onQueryChanged() { if (field.text !== bar.app.query) field.text = bar.app.query; } }
    height: 40
    TextField {
        id: field
        x: 8; anchors.verticalCenter: parent.verticalCenter
        width: Math.min(420, Math.max(Math.min(220, bar.width - 16), bar.width * 0.4)); implicitHeight: 30
        hint: qsTr("Search:")
        onTextChanged: bar.app.query = text
        onAccepted: bar.app.refocus(true)
        onCancelled: { text = ""; bar.app.refocus(); }
        input.Keys.onDownPressed: bar.app.refocus(true)
        BarButton {
            anchors.right: parent.right; anchors.rightMargin: 2; anchors.verticalCenter: parent.verticalCenter; implicitHeight: 26
            icon: field.text ? "close" : "search"; tip: field.text ? qsTr("Clear search  ·  Esc") : bar.app.inVirtual || bar.app.inTrash ? qsTr("Search here") : qsTr("Search here and subfolders")
            onActivated: { if (!field.text) return field.input.forceActiveFocus(); field.text = ""; bar.app.refocus(); }
        }
    }
    Row {
        id: filters
        visible: field.text !== "" && bar.width >= 560
        anchors.left: field.right; anchors.leftMargin: 8; anchors.verticalCenter: parent.verticalCenter; spacing: 2
        BarButton {
            readonly property string cur: bar.app.listing.findKind
            drop: true; on: cur !== ""; label: Menus.labelOf(Menus.kinds(), cur); tip: qsTr("What kind of file")
            onActivated: from => bar.app.menu.openFrom(from, Menus.choice(Menus.kinds(), "findKind", cur))
        }
        BarButton {
            readonly property string cur: bar.app.listing.findDate
            drop: true; on: cur !== ""; label: Menus.labelOf(Menus.dates(), cur); tip: qsTr("When it changed")
            onActivated: from => bar.app.menu.openFrom(from, Menus.choice(Menus.dates(), "findDate", cur))
        }
        PlayingBars { anchors.verticalCenter: parent.verticalCenter; visible: bar.app.listing.searching > 0 }
    }
    Text {
        anchors.left: filters.visible ? filters.right : field.right; anchors.leftMargin: 16; anchors.right: parent.right; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter
        visible: width >= 90; horizontalAlignment: Text.AlignRight; elide: Text.ElideRight
        text: bar.app.statusText
        color: Theme.muted; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 13; font.letterSpacing: Theme.angular ? 1 : 0.2
        font.capitalization: Theme.angular ? Font.AllUppercase : Font.MixedCase
    }
}
