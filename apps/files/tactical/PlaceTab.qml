import QtQuick
import Nakar.Parts
import Nakar.Files

// A tab of the top bar: a place, by its icon. The one in use, in cream. Middle click opens it in a new tab, and what is dropped on it goes there.
Item {
    id: tab
    required property var app
    property string icon: ""
    property string text: ""
    property string path: ""
    property string tip: ""
    property bool on: false
    signal clicked()
    readonly property bool hot: mouse.containsMouse || spot.containsDrag
    width: 38; height: parent.height
    Plate {
        visible: tab.on || tab.hot
        anchors.fill: parent; anchors.topMargin: 5; anchors.bottomMargin: 3
        skew: Math.min(18, tab.width * 0.22); fill: spot.containsDrag ? Theme.red : tab.on ? Theme.cream : Theme.creamA(0.08)
    }
    VIcon { visible: tab.icon !== ""; anchors.centerIn: parent; name: tab.icon || "mark"; size: 22; color: tab.on ? Theme.nav : Theme.cream; opacity: tab.on || tab.hot ? 1 : 0.7 }
    Text { visible: tab.text !== ""; anchors.centerIn: parent; text: tab.text; color: Theme.creamA(tab.hot ? 1 : 0.7); font.family: Theme.ui; font.pixelSize: 22; font.weight: Font.Bold }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.MiddleButton | Qt.RightButton
        onClicked: ev => {
            if (ev.button === Qt.LeftButton) return tab.clicked();
            if (!tab.path) return;
            if (ev.button === Qt.MiddleButton) return tab.app.newTab(tab.path);
            const p = mapToItem(null, ev.x, ev.y);
            tab.app.menu.openAt(p.x, p.y, tab.app.placeMenu(tab.path));
        }
    }
    DropSpot { id: spot; anchors.fill: parent; app: tab.app; path: tab.path; enabled: tab.path !== ""; opens: !tab.on; onWaited: tab.app.navigate(tab.path) }
    Tip { shown: mouse.containsMouse; text: tab.tip }
}
