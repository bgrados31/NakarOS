// Launcher: rises from the window bar. Start typing and it finds apps, files, calculations, and commands.
import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre
import Nakar.Panels
import org.kde.kirigami as Kirigami

Item {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    readonly property bool searching: nakar.finder.asked !== ""
    readonly property bool low: height < 620
    Kirigami.Theme.inherit: false; Kirigami.Theme.textColor: c.text     // monochrome icons
    readonly property var places: ({sheet: frame})      // what the intro shows
    Item { id: frame; x: sheet.x; y: searches.y; width: sheet.width; height: sheet.y + sheet.height - searches.y }
    // It appears where it belongs: the window arrives without a size, and nothing should be seen growing into it
    property bool placed: false
    opacity: 0
    readonly property bool still: !nakar.prefs.animations || nakar.quality === "light"
    NumberAnimation { id: arrives; target: root; property: "opacity"; from: 0; to: 1; duration: root.still ? 0 : 130; easing.type: Easing.OutQuad }
    Timer { id: settle; interval: 24; onTriggered: if (root.width > 0 && root.height > 0) { root.placed = true; arrives.restart() } }
    onWidthChanged: if (!placed) settle.restart()
    onHeightChanged: if (!placed) settle.restart()
    function prepares() { arrives.stop(); placed = false; opacity = 0; settle.restart(); field.text = ""; start.all = false; start.marked = -1; menu.close(); field.forceActiveFocus() }
    onVisibleChanged: if (visible) prepares()
    Component.onCompleted: prepares()
    Connections { target: root.nakar.finder; function onTextChanged() { if (field.text !== root.nakar.finder.text) field.text = root.nakar.finder.text } }

    Crystal {
        anchors.fill: parent
        nakar: root.nakar; screen: root.QsWindow.window?.screen
        origin: Qt.point(0, root.nakar.theme.layout("bar").edge === "top" ? root.nakar.theme.layout("bar").size : 0)
        drops: [sheet, searches]
        tint: Qt.alpha(root.c.surface, root.nakar.wallpaper.fog(.72))
        melt: 40; bevel: 20
    }
    Droplet {
        id: searches
        nakar: root.nakar; glides: root.placed
        anchors { horizontalCenter: parent.horizontalCenter; bottom: sheet.top; bottomMargin: 8 }
        width: Math.min(root.searching ? 560 : 460, root.width - 40); height: 54
        MouseArea { anchors.fill: parent; cursorShape: Qt.IBeamCursor; onClicked: field.forceActiveFocus() }
        VIcon { x: 18; anchors.verticalCenter: parent.verticalCenter; size: 22; name: "search"; opacity: root.nakar.finder.searching ? .45 : 1 }
        TextInput {
            id: field
            anchors { left: parent.left; leftMargin: 52; right: clean.left; rightMargin: 4; verticalCenter: parent.verticalCenter }
            focus: true; clip: true; selectByMouse: true; color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
            font { family: Theme.ui; pixelSize: 18; weight: 540 }
            onTextChanged: { root.nakar.finder.text = text; start.marked = -1; if (text) start.all = false }
            onAccepted: root.searching ? found.opens() : start.opens()
            Keys.onPressed: e => {
                const ctrl = e.modifiers & Qt.ControlModifier
                if (menu.visible) {
                    if (e.key === Qt.Key_Down) menu.step(1); else if (e.key === Qt.Key_Up) menu.step(-1); else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) menu.activate(); else if (e.key === Qt.Key_Escape) menu.close()
                } else if (e.key === Qt.Key_Down || e.key === Qt.Key_Up) { const d = e.key === Qt.Key_Down ? 1 : -1; root.searching ? found.moves(d) : start.moves(0, d) }
                else if (!root.searching && !text && (e.key === Qt.Key_Left || e.key === Qt.Key_Right)) start.moves(e.key === Qt.Key_Right ? 1 : -1, 0)
                else if (e.key === Qt.Key_Tab && !root.searching) start.all = !start.all
                else if (ctrl && e.key === Qt.Key_Return && root.searching) found.reveal()
                else return
                e.accepted = true
            }
            Say { visible: !field.text && !field.preeditText; anchors.fill: parent; text: qsTr("Search anything or calculate"); quiet: true; size: root.width < 560 ? 15 : 17; verticalAlignment: Text.AlignVCenter }
        }
        RoundButton { id: clean; visible: field.text !== ""; anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter } size: 34; icon: "close"; tip: qsTr("Clear", "search"); onClicked: { field.text = ""; field.forceActiveFocus() } }
    }
    Droplet {
        id: sheet
        nakar: root.nakar; glides: root.placed
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 6 }
        width: Math.min(root.searching ? 780 : 720, parent.width - 28); height: Math.min(580, parent.height - 76); radius: 38
        MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons }
        Start {
            id: start
            nakar: root.nakar
            anchors { fill: parent; margins: 18; topMargin: 14; bottomMargin: 64 }
            visible: !root.searching
            onMenu: (id, mouse, from) => { const p = from.mapToItem(menu, mouse.x, mouse.y); menu.to(id, p.x, p.y) }
        }
        Found {
            id: found
            nakar: root.nakar
            anchors { fill: parent; margins: 16; topMargin: 12 }
            visible: root.searching
            onMenu: (id, mouse, from) => { const p = from.mapToItem(menu, mouse.x, mouse.y); menu.to(id, p.x, p.y) }
        }
        // who and log out
        Item {
            visible: !root.searching
            anchors { bottom: parent.bottom; left: parent.left; right: parent.right; margins: 14; bottomMargin: 10 } height: 44
            readonly property string who: Quickshell.env("USER") || ""
            id: foot
            Rectangle { x: 4; width: 38; height: 38; radius: 19; color: Theme.red; anchors.verticalCenter: parent.verticalCenter; Say { anchors.centerIn: parent; title: true; size: 18; color: Theme.redText; text: foot.who.slice(0, 1).toUpperCase() } }
            Say { visible: root.width > 520; x: 54; anchors.verticalCenter: parent.verticalCenter; strong: 620; text: foot.who.slice(0, 1).toUpperCase() + foot.who.slice(1) }
            Row {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter } spacing: 2
                Repeater {
                    model: [["home", qsTr("Home folder"), ""], ["docs", qsTr("Documents"), "DOCUMENTS"], ["download", qsTr("Downloads"), "DOWNLOAD"], ["image", qsTr("Pictures"), "PICTURES"]]
                    RoundButton { required property var modelData; size: 40; icon: modelData[0]; tip: modelData[1]; onClicked: { root.nakar.launcherOpen = false; Quickshell.execDetached(["sh", "-c", "xdg-open \"$([ -n \"$1\" ] && xdg-user-dir \"$1\" || echo \"$HOME\")\"", "sh", modelData[2]]) } }
                }
                Rectangle { width: 1; height: 24; anchors.verticalCenter: parent.verticalCenter; color: Theme.creamA(.16) }
                RoundButton { size: 40; icon: "gear"; tip: qsTr("Settings"); onClicked: root.nakar.launch("settings") }
                RoundButton { size: 40; icon: "power"; tip: qsTr("Power & session"); onClicked: root.nakar.show("session") }
            }
        }
    }
    MenuApp { id: menu; nakar: root.nakar; onDone: root.nakar.launcherOpen = false }
}
