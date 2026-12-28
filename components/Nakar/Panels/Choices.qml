// What an app that stays running without a window offers: its own menu, as one more page of the control center.
import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre

PanelPage {
    id: root
    property string which: ""                // the `id` of the app in `nakar.system.tray`
    readonly property var item: nakar?.system.tray.find(t => t.id === which) ?? null
    property var way: []                     // the menus inside others, up to the one being seen
    title: way.length ? words(way[way.length - 1].text) : item ? nakar.apps.resident(item).name : ""
    onItemChanged: if (!item && which && nakar) Qt.callLater(returns)        // it has just been closed
    function words(t) { return String(t).replace(/__/g, "\u0001").replace(/_/g, "").replace(/\u0001/g, "_") }     // the letter that some mark for the keyboard
    function back() { if (way.length) way = way.slice(0, -1); else returns() }
    QsMenuOpener { id: opener; menu: root.way.length ? root.way[root.way.length - 1] : root.item?.menu ?? null }
    readonly property var entries: root.item?.entries ?? opener.children?.values ?? []       // `entries`: a made-up one, in the tests
    Flickable {
        width: parent.width; height: Math.min(contentHeight, 420); contentHeight: list.implicitHeight; clip: true; boundsBehavior: Flickable.StopAtBounds; interactive: contentHeight > height
        Column {
            id: list
            width: parent.width; spacing: 2
            Repeater {
                model: root.entries
                Item {
                    id: one
                    required property var modelData
                    width: list.width; height: modelData.isSeparator ? 9 : 48
                    Rectangle { visible: one.modelData.isSeparator; anchors.centerIn: parent; width: parent.width - 28; height: 1; color: Theme.creamA(.12) }
                    ItemRow {
                        visible: !one.modelData.isSeparator
                        opacity: one.modelData.enabled ? 1 : .45; pressable: one.modelData.enabled
                        icon: one.modelData.checkState === Qt.Checked ? "check" : ""; chosen: one.modelData.checkState === Qt.Checked
                        title: root.words(one.modelData.text); inset: 46
                        onTouches: if (one.modelData.hasChildren) root.way = root.way.concat([one.modelData]); else { one.modelData.triggered(); if (one.modelData.buttonType === QsMenuButtonType.None) root.nakar.panel = "" }
                        VIcon { visible: one.modelData.hasChildren; anchors.verticalCenter: parent?.verticalCenter; name: "forward"; size: 16; color: Theme.muted }
                    }
                }
            }
        }
    }
}
