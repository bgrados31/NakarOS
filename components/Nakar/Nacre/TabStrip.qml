import QtQuick
import Nakar.Parts

// Window tabs in an island: `items` are { label, icon }. Click to show; middle-click or × to close; ＋ for a new one.
// `dot`, a color, says that something happened there.
// With `accepts(urls, i)` they also accept files: hovering a drag opens the tab. Same as Tabs, from Piezas.
Item {
    id: tabs
    objectName: "wide"
    property var items: []
    property int current: 0
    property var accepts: null
    property Item behind: null
    property string addTip: qsTr("New tab  ·  Ctrl+T")
    signal picked(int i)
    signal closed(int i)
    signal added()
    signal dropped(var ev, int i)
    readonly property int count: items.length
    readonly property real tabW: Math.max(84, Math.min(210, (width - 44) / Math.max(1, count)))
    height: 40
    MouseArea { anchors.fill: parent }
    Glass { anchors.fill: parent; behind: tabs.behind }
    Flickable {
        id: flick
        anchors.fill: parent; anchors.margins: 4; anchors.rightMargin: 40
        contentWidth: tabs.count * tabs.tabW; clip: true; boundsBehavior: Flickable.StopAtBounds
        readonly property real want: tabs.current * tabs.tabW
        function ensure() { contentX = Math.max(0, Math.min(contentWidth - width, Math.min(want, Math.max(contentX, want + tabs.tabW - width)))); }
        onWantChanged: Qt.callLater(ensure)
        onWidthChanged: Qt.callLater(ensure)
        onContentWidthChanged: Qt.callLater(ensure)
        Drop { width: flick.contentWidth; height: flick.height; from: flick.want; to: flick.want + tabs.tabW }
        Repeater {
            model: tabs.count
            Item {
                id: tab
                required property int index
                readonly property var info: tabs.items[index] || ({})
                readonly property bool on: index === tabs.current
                readonly property bool hot: mouse.containsMouse || drop.containsDrag || cross.hot
                x: index * tabs.tabW; width: tabs.tabW; height: flick.height
                Accessible.role: Accessible.PageTab; Accessible.name: info.label || ""
                Rectangle { anchors.fill: parent; radius: Theme.r(height / 2); color: drop.containsDrag ? Theme.fade(Theme.red, 0.3) : Theme.creamA(tab.hot && !tab.on ? 0.06 : 0) }
                VIcon { id: sign; x: 12; anchors.verticalCenter: parent.verticalCenter; name: tab.info.icon || "folder"; size: 17; color: tab.on ? Theme.accentText : Theme.cream }
                Rectangle { visible: !!tab.info.dot; x: sign.x + 11; y: sign.y - 1; width: 8; height: 8; radius: 4; color: tab.info.dot || "transparent" }
                Say { anchors.left: sign.right; anchors.leftMargin: 8; anchors.right: parent.right; anchors.rightMargin: cross.visible ? 28 : 10; anchors.verticalCenter: parent.verticalCenter; text: tab.info.label || ""; size: 13; strong: tab.on ? 660 : 520; color: tab.on ? Theme.accentText : Theme.cream }
                MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.MiddleButton; cursorShape: Qt.PointingHandCursor; onClicked: ev => ev.button === Qt.MiddleButton ? tabs.closed(tab.index) : tabs.picked(tab.index) }
                RoundButton { id: cross; visible: tab.on || tab.hot; anchors.right: parent.right; anchors.rightMargin: 4; anchors.verticalCenter: parent.verticalCenter; size: 24; icon: "close"; onClicked: tabs.closed(tab.index) }
                DropArea {
                    id: drop
                    anchors.fill: parent; enabled: !!tabs.accepts
                    onEntered: drag => drag.accepted = drag.hasUrls && tabs.accepts(drag.urls, tab.index)
                    onDropped: ev => tabs.dropped(ev, tab.index)
                }
                Timer { interval: 700; running: drop.containsDrag && !tab.on; onTriggered: tabs.picked(tab.index) }
            }
        }
    }
    RoundButton { anchors.right: parent.right; anchors.rightMargin: 4; anchors.verticalCenter: parent.verticalCenter; size: 32; icon: "plus"; tip: tabs.addTip; onClicked: tabs.added() }
}
