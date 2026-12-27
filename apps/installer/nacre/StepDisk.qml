// Where it goes. The pearl is the disk: what stays is blue and what is for NakarOS, coral; with Windows beside it, the border is dragged on it.
import QtQuick
import Quickshell
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: step
    required property var app
    required property var face
    readonly property var pearl: face.pearl
    readonly property bool hand: app.way === "piece"
    // The room between the title and what is below: the pearl takes the middle of it
    readonly property real middle: (160 + under.y) / 2 + 26
    readonly property real radius: Math.max(50, Math.min(height * 0.18, (under.y - 160) / 2 - 34))
    readonly property string stays: { const w = app.windows; if (!app.disk) return ""; if (!app.way) return app.windows ? "Windows" : qsTr("Files");      // untranslated: Windows
        if (app.way === "beside") { const p = app.disk.parts.find(p => p.path === app.room.from); return p ? face.pieceName(p) : qsTr("The rest"); } return qsTr("The rest"); }

    // With several disks, which one
    Pill {
        id: which
        visible: !!step.app.disks && step.app.disks.length > 1
        anchors.horizontalCenter: parent.horizontalCenter; y: 92; tall: 38; z: 30
        label: step.app.disk ? step.face.diskLine(step.app.disk) : ""; after: "chev"; onClicked: list.open = !list.open
    }
    Menu0 {
        id: list
        anchors.horizontalCenter: parent.horizontalCenter; y: 136; width: 440
        rows: (step.app.disks || []).map(d => ({ id: d.path, name: step.face.diskLine(d), detail: d.parts.filter(p => p.kind === "windows" || p.kind === "linux").map(p => p.name).join(", ") || (d.parts.length ? qsTr("Files") : qsTr("Empty", "disk")), on: d.path === step.app.drive }))
        onPicked: id => step.app.pick(id)
    }

    // ── the disk ──
    component Side: Column {
        property bool before: false
        property string name: ""
        property real bytes: 0
        visible: bytes > 0 && !step.hand
        x: before ? step.pearl.cx - step.radius - 40 - width : step.pearl.cx + step.radius + 40; y: step.middle - height / 2; width: 230
        Line { width: parent.width; horizontalAlignment: before ? Text.AlignRight : Text.AlignLeft; title: true; size: 19; text: name }
        Line { width: parent.width; horizontalAlignment: before ? Text.AlignRight : Text.AlignLeft; quiet: true; size: 16; text: qsTr("%1 GB").arg(step.face.gb(bytes)) }
    }
    Side { before: true; name: step.stays; bytes: !step.app.disk || step.app.way === "erase" ? 0 : !step.app.way ? step.app.disk.size : (step.app.way === "beside" ? step.app.disk.parts.find(p => p.path === step.app.room.from) || { size: 0 } : step.app.disk).size - step.app.mine }
    Side { name: "NakarOS"; bytes: step.app.disk && step.app.way ? step.app.mine : 0 }      // untranslated
    MouseArea {
        visible: step.face.grip; x: step.pearl.cx - width / 2; y: step.middle - height / 2; width: 2 * step.radius; height: width; cursorShape: Qt.SplitHCursor; preventStealing: true; activeFocusOnTab: true
        Accessible.role: Accessible.Slider; Accessible.name: qsTr("Share the disk: drag the border")
        onPressed: m => { step.pearl.held = true; step.face.drag(m.x / width); }
        onPositionChanged: m => { if (pressed) step.face.drag(m.x / width); step.pearl.wake(); }
        onReleased: step.pearl.held = false
        Keys.onLeftPressed: step.face.shareTo(step.app.mine + 1073741824)
        Keys.onRightPressed: step.face.shareTo(step.app.mine - 1073741824)
        Rectangle { visible: parent.activeFocus; anchors { fill: parent; margins: -7 } radius: width / 2; color: "transparent"; border { width: 2; color: "#ccecf7f5" } }
    }

    // ── what to do with it ──
    Column {
        id: under
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 104 } width: Math.min(parent.width - 80, 900); spacing: 14
        // By hand: which piece
        Rectangle {
            visible: step.hand; anchors.horizontalCenter: parent.horizontalCenter; width: 620; height: Math.min(pieces.contentHeight + 20, 236); radius: 28; color: Ink.fill; border { width: 1; color: Ink.line }
            Roll {
                id: pieces
                anchors { fill: parent; margins: 10 } back: "#17404a"; spacing: 2
                model: step.hand ? step.app.pieces.filter(p => p.size >= 1073741824 || p.kind !== "free") : []
                delegate: Tap {
                    id: piece
                    required property var modelData
                    width: ListView.view.width - 10; height: 50; radius: 18; bare: true; enabled: modelData.fits; opacity: enabled ? 1 : 0.4; name: step.face.pieceName(modelData); role: Accessible.RadioButton
                    readonly property bool mine: step.app.piece === modelData.id
                    color: mine ? "#33bee8e8" : hot ? "#21bee8e8" : "transparent"
                    onClicked: step.app.piece = modelData.id
                    Rectangle { x: 16; anchors.verticalCenter: parent.verticalCenter; width: 14; height: 14; radius: 7; color: piece.mine ? Ink.red : piece.modelData.kind === "windows" ? "#4ea6dc" : piece.modelData.kind === "free" ? "transparent" : "#8fb9be"; border { width: piece.modelData.kind === "free" ? 1.5 : 0; color: Ink.dim } }
                    Line { x: 44; width: parent.width * 0.5; anchors.verticalCenter: parent.verticalCenter; strong: 620; text: piece.name }
                    Line { anchors { right: parent.right; rightMargin: 18; verticalCenter: parent.verticalCenter } quiet: true; text: (piece.modelData.kind === "free" ? "" : piece.modelData.id.replace("/dev/", "") + " · ") + (piece.modelData.size < 1073741824 ? qsTr("%1 MB").arg(Math.round(piece.modelData.size / 1048576)) : qsTr("%1 GB").arg(step.face.gb(piece.modelData.size))) }
                }
            }
        }
        Row {
            visible: step.hand; anchors.horizontalCenter: parent.horizontalCenter; spacing: 10
            Pill { tall: 42; icon: "sliders"; label: qsTr("Partition editor"); onClicked: { step.app.minimized = true; Quickshell.execDetached(["partitionmanager"]); } }
            Pill { tall: 42; icon: "refresh"; label: qsTr("Look again"); onClicked: step.app.look() }
        }
        // Why it cannot go next to what there is, and what can be done about it
        Rectangle {
            visible: !!step.face.trouble; anchors.horizontalCenter: parent.horizontalCenter; width: 660; height: why.height + 32; radius: 24; color: Ink.fill; border { width: 1; color: Ink.line }
            VIcon { x: 20; y: 18; name: "info"; size: 20; color: Ink.dim }
            Column { id: why; x: 54; y: 16; width: parent.width - x - again.width - 34; spacing: 3; Line { width: parent.width; wrapMode: Text.Wrap; strong: 650; text: step.face.trouble ? step.face.trouble.title : "" } Line { width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 14; text: step.face.trouble ? step.face.trouble.text : "" } }
            Pill { id: again; anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } tall: 42; label: qsTr("Look again"); onClicked: step.app.look() }
        }
        Grid {
            id: ways
            anchors.horizontalCenter: parent.horizontalCenter; spacing: 14
            // With several systems there are more ways: in two rows
            columns: step.face.options.length > 4 ? 3 : Math.max(1, step.face.options.length)
            readonly property real wide: Math.min(260, (under.width - 14 * (columns - 1)) / columns)
            property real tall: 0
            Repeater {
                id: cards
                model: step.face.options
                Card {
                    required property var modelData
                    width: ways.wide; height: ways.tall; title: modelData.name; text: modelData.what
                    onImplicitHeightChanged: ways.measure()
                    on: step.app.way === modelData.id && (!modelData.path || step.app.leaves?.path === modelData.path)
                    onClicked: { step.app.piece = modelData.path || ""; step.app.way = modelData.id; if (modelData.id === "erase" && step.app.disk.parts.length || modelData.id === "replace") step.face.act("scare"); }
                }
                onCountChanged: ways.measure()
            }
            function measure() { let t = 0; for (let i = 0; i < cards.count; i++) t = Math.max(t, cards.itemAt(i) ? cards.itemAt(i).implicitHeight : 0); tall = t; }
        }
        Tap {
            visible: !!step.app.disk && step.app.way !== "" && !step.hand
            anchors.horizontalCenter: parent.horizontalCenter; bare: true; radius: 23; height: 46; width: lock.width + 36; name: lockText.text; role: Accessible.CheckBox; Accessible.checked: step.app.encrypt
            onClicked: step.app.encrypt = !step.app.encrypt
            Row {
                id: lock
                anchors.centerIn: parent; spacing: 14
                Line { id: lockText; anchors.verticalCenter: parent.verticalCenter; strong: 600; text: qsTr("Protect the disk with my password") }
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter; width: 42; height: 25; radius: 13; color: step.app.encrypt ? Ink.sure : "#38dcf5f5"; Behavior on color { ColorAnimation { duration: 160 } }
                    Rectangle { x: step.app.encrypt ? 20 : 3; y: 3; width: 19; height: 19; radius: 10; color: "white"; Behavior on x { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } } }
                }
            }
        }
        Line { visible: step.app.encrypt && !step.hand; anchors.horizontalCenter: parent.horizontalCenter; quiet: true; size: 14; text: qsTr("It is asked for every time it starts. If you forget it, your files are lost") }
        Pill { visible: step.app.blind || !!step.app.disks && !step.app.disk; anchors.horizontalCenter: parent.horizontalCenter; icon: "refresh"; label: qsTr("Look again"); onClicked: step.app.look() }
    }
}
