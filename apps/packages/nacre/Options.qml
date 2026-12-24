import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// How the archive is saved: name, format, compression level, password, and more. Options unsupported by a format are hidden.
Item {
    id: sheet
    objectName: "panel"
    required property var app
    readonly property var m: app.make
    property Item behind: null
    property bool closable: false
    signal closed()
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onWheel: w => w.accepted = true }
    Glass { anchors.fill: parent; behind: sheet.behind; radius: 26; tint: Theme.dark ? 0.82 : 0.78 }
    component Head: Say { leftPadding: 10; topPadding: 8; size: 13; strong: 640; color: Theme.muted }
    Flickable {
        id: flick
        anchors.fill: parent; anchors.margins: 14
        contentHeight: col.height; clip: true; boundsBehavior: Flickable.StopAtBounds
        Column {
            id: col
            width: parent.width; spacing: 4
            Item {
                width: parent.width; height: 34
                Say { x: 10; anchors.verticalCenter: parent.verticalCenter; title: true; size: 19; text: sheet.app.converting ? qsTr("Save as another format") : qsTr("New archive") }
                RoundButton { visible: sheet.closable; anchors.right: parent.right; anchors.rightMargin: 4; size: 32; icon: "close"; tip: qsTr("Close  ·  Esc"); onClicked: sheet.closed() }
            }
            Head { text: qsTr("Name") }
            TextField {
                id: name
                x: 10; width: parent.width - 20; suffix: "." + sheet.m.format; text: sheet.m.name; enabled: !sheet.m.several
                opacity: enabled ? 1 : 0.4
                input.onTextEdited: sheet.m.name = text
                Connections { target: sheet.m; function onNameChanged() { if (name.text !== sheet.m.name) name.text = sheet.m.name; } }
                onAccepted: sheet.app.actions.act("create"); onCancelled: sheet.app.refocus()
            }
            Head { text: qsTr("Format") }
            Segments {
                id: main
                x: 10
                readonly property bool tar: sheet.m.format.startsWith("tar")
                pad: 22
                options: [{ id: "zip", label: "ZIP" }, { id: "7z", label: "7Z" }, { id: "tar", label: tar ? sheet.m.info.label : "TAR" }]
                current: tar ? "tar" : sheet.m.format
                onPicked: id => id === "tar" ? sheet.app.menu.openFrom(main, Menus.formats(sheet.app).slice(2), true) : sheet.app.actions.act("format:" + id)
            }
            Say { x: 10; width: parent.width - 20; wrapMode: Text.Wrap; quiet: true; size: 12.5; topPadding: 2; bottomPadding: 6; text: sheet.m.info.line }
            Item {
                visible: sheet.m.canLevel; width: parent.width; height: 54
                Say { x: 10; size: 13.5; strong: 580; text: qsTr("Size") }
                Say { anchors.right: parent.right; anchors.rightMargin: 10; size: 13.5; strong: 600; color: Theme.accentText; text: sheet.m.levels[sheet.m.level - 1] }
                Vessel { x: 10; y: 24; width: parent.width - 20; thick: 8; step: 0.25; value: (sheet.m.level - 1) / 4; onMoved: v => sheet.m.level = Math.round(v * 4) + 1 }
            }
            Column {
                visible: sheet.m.canPassword
                width: parent.width; spacing: 4
                Head { text: qsTr("Password") }
                Item {
                    x: 10; width: parent.width - 20; height: pw.height
                    TextField {
                        id: pw
                        property bool seen: false
                        width: parent.width; hint: qsTr("No password"); icon: "lock"; text: sheet.m.password
                        input.echoMode: seen ? TextInput.Normal : TextInput.Password; input.rightPadding: 34
                        input.onTextEdited: sheet.m.password = text
                        Connections { target: sheet.m; function onPasswordChanged() { if (pw.text !== sheet.m.password) pw.text = sheet.m.password; } }
                        onAccepted: sheet.app.actions.act("create"); onCancelled: sheet.app.refocus()
                    }
                    RoundButton { visible: pw.text !== ""; anchors.right: parent.right; anchors.rightMargin: 5; anchors.verticalCenter: parent.verticalCenter; size: 32; icon: "eye"; on: pw.seen; tip: pw.seen ? qsTr("Hide", "password") : qsTr("Show it"); onClicked: pw.seen = !pw.seen }
                }
                Toggle { visible: sheet.m.format === "7z" && sheet.m.password !== ""; width: parent.width; text: qsTr("Encrypt file names too"); hint: qsTr("Contents are hidden without the password"); on: sheet.m.encryptNames; onToggled: sheet.m.encryptNames = !sheet.m.encryptNames }
            }
            Item { width: 1; height: 4 }
            Rectangle { x: 10; width: parent.width - 20; height: 1; color: Theme.creamA(0.1) }
            PickRow { visible: sheet.m.canSplit; width: parent.width; text: qsTr("Split into volumes"); value: sheet.m.splits.find(s => s.id === sheet.m.split).label.split(",")[0]; onOpened: from => sheet.app.menu.openFrom(from, Menus.splits(sheet.app), true) }
            Toggle { visible: !sheet.app.converting && sheet.m.items.length > 1; width: parent.width; text: qsTr("One archive per item"); on: sheet.m.separate; onToggled: sheet.m.separate = !sheet.m.separate }
            Toggle { visible: sheet.m.format === "7z"; width: parent.width; text: qsTr("Solid compression"); hint: qsTr("Smaller size, but extracting a single file is slower"); on: sheet.m.solid; onToggled: sheet.m.solid = !sheet.m.solid }
            Toggle { visible: !sheet.app.converting; width: parent.width; text: qsTr("Skip junk files"); hint: qsTr("Junk files from other systems, like Thumbs.db"); on: sheet.m.junk; onToggled: sheet.m.junk = !sheet.m.junk }
            Toggle { width: parent.width; text: qsTr("Verify when done"); on: sheet.m.verify; onToggled: sheet.m.verify = !sheet.m.verify }
            Toggle { width: parent.width; text: sheet.app.converting ? qsTr("Move original to Trash") : qsTr("Move originals to Trash"); on: sheet.m.trashAfter; onToggled: sheet.m.trashAfter = !sheet.m.trashAfter }
        }
    }
    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 3; anchors.top: flick.top; anchors.bottom: flick.bottom }
}
