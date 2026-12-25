import QtQuick

// Window tabs: `items` are { label, icon }. Click to show; middle-click or × to close; ＋ for a new one.
// With `accepts(urls, i)` they also accept files: hovering a drag over a tab opens it.
Item {
    id: tabs
    property var items: []
    property int current: 0
    property var accepts: null
    property bool caps: false            // narrow capitals, as the bars of angular themes
    signal picked(int i)
    signal closed(int i)
    signal added()
    signal dropped(var ev, int i)
    readonly property int count: items.length
    readonly property real tabW: Math.max(Math.min(110, width - 40), Math.min(210, (width - 36) / Math.max(1, count) - 3))
    height: 40
    clip: true
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.LeftButton | Qt.MiddleButton; onDoubleClicked: tabs.added(); onClicked: ev => { if (ev.button === Qt.MiddleButton) tabs.added(); } }
    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: row.width; flickableDirection: Flickable.HorizontalFlick; boundsBehavior: Flickable.StopAtBounds
        // the active one, always in view
        readonly property real want: tabs.current * (tabs.tabW + 3)
        function ensure() {
            if (want < contentX) contentX = want;
            else if (want + tabs.tabW > contentX + width) contentX = Math.max(0, Math.min(contentWidth - width, want + tabs.tabW - width));
            if (contentX > Math.max(0, contentWidth - width)) contentX = Math.max(0, contentWidth - width);
        }
        onWantChanged: Qt.callLater(ensure)
        onWidthChanged: Qt.callLater(ensure)
        onContentWidthChanged: Qt.callLater(ensure)
        Row {
            id: row
            height: tabs.height; spacing: 3
            Repeater {
                model: tabs.count
                Item {
                    id: tab
                    required property int index
                    readonly property var info: tabs.items[index] || ({})
                    readonly property bool on: index === tabs.current
                    readonly property bool hot: mouse.containsMouse || drop.containsDrag || cross.containsMouse
                    width: tabs.tabW; height: row.height
                    Rectangle {
                        anchors.fill: parent; anchors.topMargin: 5; anchors.bottomMargin: Theme.angular ? 0 : 3
                        radius: Theme.radius
                        color: drop.containsDrag ? Theme.fade(Theme.red, 0.3) : Theme.creamA(tab.on ? 0.1 : tab.hot ? 0.06 : 0)
                    }
                    Rectangle { visible: tab.on; anchors.bottom: parent.bottom; anchors.bottomMargin: Theme.angular ? 0 : 3; x: Theme.angular ? 0 : 12; width: parent.width - 2 * x; height: 2; color: Theme.red }
                    VIcon { id: sign; x: 11; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: 1; name: tab.info.icon || "folder"; size: 14; color: tab.on ? Theme.cream : Theme.muted }
                    Text {
                        anchors.left: sign.right; anchors.leftMargin: 8; anchors.right: parent.right; anchors.rightMargin: cross.visible ? 26 : 10
                        anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: 1
                        text: tab.info.label || ""; elide: Text.ElideRight
                        color: tab.on ? Theme.cream : Theme.muted; font.family: tabs.caps ? Theme.cond : Theme.ui; font.pixelSize: tabs.caps ? 14 : 13; font.weight: tab.on || tabs.caps ? Font.DemiBold : Font.Medium
                        font.letterSpacing: tabs.caps ? 1 : 0; font.capitalization: tabs.caps ? Font.AllUppercase : Font.MixedCase
                    }
                    MouseArea {
                        id: mouse
                        anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.MiddleButton; cursorShape: Qt.PointingHandCursor
                        onClicked: ev => ev.button === Qt.MiddleButton ? tabs.closed(tab.index) : tabs.picked(tab.index)
                    }
                    MouseArea {
                        id: cross
                        visible: tabs.count > 1 && (tab.on || tab.hot)
                        anchors.right: parent.right; anchors.rightMargin: 2; anchors.verticalCenter: parent.verticalCenter; width: 24; height: 26
                        hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: tabs.closed(tab.index)
                        VIcon { anchors.centerIn: parent; name: "close"; size: 9; color: Theme.cream; opacity: cross.containsMouse ? 1 : 0.5 }
                    }
                    DropArea {
                        id: drop
                        anchors.fill: parent; enabled: !!tabs.accepts
                        onEntered: drag => drag.accepted = drag.hasUrls && tabs.accepts(drag.urls, tab.index)
                        onDropped: ev => tabs.dropped(ev, tab.index)
                    }
                    Timer { interval: 700; running: drop.containsDrag && !tab.on; onTriggered: tabs.picked(tab.index) }
                }
            }
            BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "plus"; tip: qsTr("New tab · Ctrl+T"); onActivated: tabs.added() }
        }
    }
}
