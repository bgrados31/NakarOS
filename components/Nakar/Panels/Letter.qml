// Letters in a bottle: write one, read the one that arrived, and review saved ones.
import QtQuick
import Nakar.Parts
import Nakar.Nacre
import Nakar.Nako

Column {
    id: root
    required property var nakar
    readonly property var b: nakar.mascot.bottles
    property string page: nakar.panelPage || (b.unread.length ? "list" : "write")      // write, read, list
    readonly property var letter: b.letter
    property var letters: []
    spacing: 16
    function refresh() { b.list(l => { root.letters = l }) }
    function day(ms) { return Qt.locale().toString(new Date(ms), "d MMMM yyyy") }        // untranslated: the format

    // ── draft being written ──
    property string to: b.draft.to ?? ""
    property string photo: b.draft.photo ?? ""
    property string kind: b.draft.paper ?? "sand"
    property string when: b.draft.when ?? (to === "me" ? "month" : "now")
    property bool busy: false
    property bool sent: false
    property string wrong: b.draft.name ? qsTr("No one on this computer is called %1. Choose who it's for").arg(b.draft.name) : ""
    readonly property bool ready: to !== "" && (paper.text.trim() !== "" || photo !== "") && !busy
    readonly property var whens: [{id: "now", name: qsTr("As soon as it arrives")}, {id: "morning", name: qsTr("Tomorrow")}, {id: "week", name: qsTr("In a week")}, {id: "month", name: qsTr("In a month")}, {id: "year", name: qsTr("In a year")}, {id: "surprise", name: qsTr("Some random day")}]
    function opens(id) {
        const d = new Date()
        if (id === "now") return 0
        if (id === "surprise") return Date.now() + (14 + Math.random() * 170) * 86400000
        if (id === "morning") d.setDate(d.getDate() + 1); else if (id === "week") d.setDate(d.getDate() + 7); else if (id === "month") d.setMonth(d.getMonth() + 1); else d.setFullYear(d.getFullYear() + 1)
        d.setHours(9, 0, 0, 0)
        return d.getTime()
    }
    function send() {
        if (!ready) return
        busy = true; wrong = ""
        b.send({to: to, text: paper.text, paper: kind, photo: photo, opens: Math.round(opens(when)), surprise: when === "surprise"}, r => { root.busy = false; if (r.ok) { root.sent = true; root.b.draft = ({}) } else root.wrong = r.error })
    }
    // Anything not yet tossed into the sea is still there when you return
    Component.onCompleted: { b.meet(); b.lookPhotos(); if (page === "list") refresh() }
    Component.onDestruction: if (!sent && (paper.text.trim() || photo)) b.draft = {to: to, text: paper.text, paper: kind, photo: photo, when: when}; else if (!sent) b.draft = ({})

    component Pill: Rectangle {
        id: pill
        property string label: ""
        property string icon: ""
        property bool on: false
        signal clicked()
        width: inside.implicitWidth + 26; height: 34; radius: 17
        color: on ? Theme.fade(Theme.red, .18) : Theme.creamA(over.containsMouse ? .11 : .06)
        Accessible.role: Accessible.RadioButton; Accessible.name: label
        Row {
            id: inside
            anchors.centerIn: parent; spacing: 7
            VIcon { visible: pill.icon !== ""; anchors.verticalCenter: parent.verticalCenter; name: pill.icon || "person"; size: 16; color: pill.on ? Theme.accentText : Theme.cream }
            Say { anchors.verticalCenter: parent.verticalCenter; text: pill.label; strong: pill.on ? 660 : 520; color: pill.on ? Theme.accentText : Theme.cream }
        }
        MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: pill.clicked() }
    }
    component Line: Item {      // one row: what it is, and next to it what you pick
        property string title: ""
        default property alias inside: slot.data
        width: root.width; height: Math.max(34, slot.implicitHeight)
        Say { height: 34; verticalAlignment: Text.AlignVCenter; quiet: true; text: parent.title }
        Flow { id: slot; x: 88; width: parent.width - 88; spacing: 8 }
    }

    Segments {
        width: parent.width; even: true; pad: 12
        current: root.page === "write" ? "write" : "list"
        options: [{id: "write", label: qsTr("Write")}, {id: "list", label: qsTr("Saved ones")}]
        onPicked: id => { root.page = id; if (id === "list") root.refresh() }
    }

    // ── escribir ──
    Column {
        visible: root.page === "write"
        width: parent.width; spacing: 16
        Line {
            title: qsTr("To")
            Repeater { model: root.b.people; Pill { required property var modelData; label: modelData.name; icon: "person"; on: root.to === modelData.user; onClicked: { root.to = modelData.user; root.wrong = "" } } }
            Pill { label: qsTr("Me, later on"); icon: "clock"; on: root.to === "me"; onClicked: { root.to = "me"; root.wrong = ""; if (root.when === "now") root.when = "month" } }
            Pill { label: qsTr("Another NakarOS"); icon: "archive"; on: root.to === "file"; onClicked: { root.to = "file"; root.wrong = "" } }
        }
        Paper {
            id: paper
            width: parent.width; editable: true; kind: root.kind; photo: root.photo; least: 250
            hint: root.to === "me" ? qsTr("Hello, future me…") : qsTr("Write anything you like. You can drop a photo here")
            sign: root.to === "me" ? "" : root.b.me
            onUnphoto: root.photo = ""
            input.Keys.onEscapePressed: root.nakar.panel = ""
            input.Keys.onReturnPressed: e => { if (e.modifiers & Qt.ControlModifier) root.send(); else e.accepted = false }
            Component.onCompleted: { text = root.b.draft.text ?? ""; input.cursorPosition = text.length; if (root.page === "write") input.forceActiveFocus() }
            Rectangle { visible: drop.containsDrag; anchors.fill: parent; radius: 10; color: Theme.fade(Theme.red, .12); border { width: 2; color: Theme.red } }
            DropArea {
                id: drop
                anchors.fill: parent; keys: ["text/uri-list"]
                onDropped: d => { const u = Array.from(d.urls).map(String).find(u => /\.(jpe?g|png|webp|avif|heic|gif|bmp|tiff?)$/i.test(u)); if (u) { root.photo = decodeURIComponent(u.replace("file://", "")); root.wrong = ""; d.accept(Qt.CopyAction) } else root.wrong = qsTr("Only photos fit in the bottle") }
            }
        }
        Line {
            title: qsTr("Paper")
            Repeater {
                model: [{id: "sand", tip: qsTr("Sand"), c: "#f3e2c2", l: "#b98a52"}, {id: "sea", tip: qsTr("Sea"), c: "#cfecea", l: "#1f8a92"}, {id: "night", tip: qsTr("Night"), c: "#262c52", l: "#f6e2a0"}, {id: "coral", tip: qsTr("Coral"), c: "#fddccf", l: "#e8604f"}]
                Item {
                    id: sheet
                    required property var modelData
                    readonly property bool on: root.kind === modelData.id
                    width: 34; height: 34
                    Accessible.role: Accessible.RadioButton; Accessible.name: modelData.tip
                    Rectangle { anchors.fill: parent; radius: 17; color: "transparent"; border { width: sheet.on ? 2 : 0; color: Theme.red } }
                    Rectangle { anchors.centerIn: parent; width: 26; height: 26; radius: 13; color: sheet.modelData.c; border { width: 1; color: Theme.creamA(.18) } Rectangle { anchors.centerIn: parent; width: 12; height: 2; radius: 1; color: sheet.modelData.l } }
                    MouseArea { id: at; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.kind = sheet.modelData.id }
                    Tip { shown: at.containsMouse; text: sheet.modelData.tip }
                }
            }
        }
        Line {
            visible: root.photo === "" && root.b.photos.length > 0
            title: qsTr("Photo")
            Repeater {
                model: root.b.photos.slice(0, Math.max(1, Math.floor((root.width - 88 + 8) / 60)))
                RoundImage {
                    id: shot
                    required property string modelData
                    width: 52; height: 52; radius: 12; source: "file://" + modelData.split("/").map(encodeURIComponent).join("/"); zoom: hover.containsMouse ? 1.08 : 1
                    MouseArea { id: hover; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.photo = shot.modelData }
                }
            }
        }
        Line {
            title: qsTr("Opens")
            Repeater { model: root.whens; Pill { required property var modelData; visible: !(modelData.id === "now" && root.to === "me"); label: modelData.name; on: root.when === modelData.id; onClicked: root.when = modelData.id } }
        }
        Item {
            width: parent.width; height: 42
            Say { anchors { left: parent.left; right: go.left; rightMargin: 16; verticalCenter: parent.verticalCenter } wrapMode: Text.Wrap; maximumLineCount: 2; size: 13; quiet: root.wrong === ""; color: root.wrong ? Theme.danger : Theme.muted; text: root.wrong || (root.to === "file" ? qsTr("It's saved to your desktop, to send however you like") : root.to === "me" ? qsTr("Until then, not even you can open it") : root.to ? qsTr("It'll arrive when they sign in on this computer") : qsTr("Choose who it's for")) }
            RoundButton { id: go; anchors.right: parent.right; size: 42; filled: true; enabled: root.ready; label: root.busy ? qsTr("Sealing the bottle…") : qsTr("Throw it into the sea"); onClicked: root.send() }
        }
    }

    // ── leer ──
    Column {
        visible: root.page === "read" && root.letter !== null
        width: parent.width; spacing: 16
        Paper {
            width: parent.width; kind: root.letter?.paper ?? "sand"; text: root.letter?.text ?? ""; photo: root.letter?.photo ?? ""
            head: root.letter ? root.letter.mine ? qsTr("You wrote this to yourself on %1").arg(root.day(root.letter.date)) : root.day(root.letter.date) : ""
            sign: root.letter?.mine ? qsTr("you") : root.letter?.from ?? ""
        }
        Row {
            spacing: 8
            RoundButton { visible: !!root.letter?.from && !root.letter.mine; size: 38; filled: true; icon: "reply"; label: qsTr("Reply"); onClicked: { const p = root.b.person(root.letter.de); root.to = p ? p.user : "file"; root.when = "now"; root.page = "write"; paper.input.forceActiveFocus() } }
            RoundButton { size: 38; soft: true; icon: "archive"; label: qsTr("Keep it"); onClicked: { root.page = "list"; root.refresh() } }
            RoundButton { size: 38; soft: true; danger: true; icon: "trash"; label: qsTr("Throw it away"); onClicked: root.b.toss(root.letter.id, () => { root.b.letter = null; root.page = "list"; root.refresh() }) }
        }
    }

    // ── saved ──
    Column {
        visible: root.page === "list" || root.page === "read" && !root.letter
        width: parent.width; spacing: 4
        ListView {
            id: shelf
            width: parent.width; height: Math.min(contentHeight, 430); visible: count > 0
            clip: true; spacing: 4; boundsBehavior: Flickable.StopAtBounds
            model: root.letters
            delegate: Item {
                id: row
                required property var modelData
                readonly property bool shut: modelData.closed
                width: shelf.width; height: 66
                Rectangle { anchors.fill: parent; radius: 18; color: Theme.creamA(!row.shut && over.containsMouse ? .09 : .04) }
                Treasure { x: 10; anchors.verticalCenter: parent.verticalCenter; width: 46; height: 46; art: 17; opacity: row.shut ? .55 : 1 }
                Column {
                    anchors { left: parent.left; leftMargin: 68; right: bin.left; rightMargin: 8; verticalCenter: parent.verticalCenter } spacing: 2
                    Say { width: parent.width; elide: Text.ElideRight; size: 15; strong: row.modelData.read || row.shut ? 580 : 720; text: row.modelData.mine ? qsTr("From you, on %1").arg(root.day(row.modelData.date)) : row.modelData.from ? qsTr("From %1").arg(row.modelData.from) : qsTr("Unsigned") }
                    Say { width: parent.width; elide: Text.ElideRight; quiet: true; size: 13; text: row.shut ? row.modelData.surprise ? qsTr("Still at sea. It'll arrive some random day") : qsTr("Still at sea. Opens on %1").arg(root.day(row.modelData.opens)) : row.modelData.text.replace(/\s+/g, " ") || qsTr("A photo") }
                }
                Rectangle { visible: !row.modelData.read && !row.shut; x: 50; y: 12; width: 10; height: 10; radius: 5; color: Theme.red }
                MouseArea { id: over; anchors.fill: parent; enabled: !row.shut; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.b.read(row.modelData.id, () => { root.page = "read" }) }
                RoundButton {
                    id: bin
                    property bool sure: false
                    anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } size: 34; icon: "trash"; danger: true; label: sure ? qsTr("Throw it away?") : ""; tip: qsTr("Throw this letter away")
                    onClicked: { if (!sure) { sure = true; return calm.start() } root.b.toss(row.modelData.id, root.refresh) }
                    Timer { id: calm; interval: 3000; onTriggered: bin.sure = false }
                }
            }
        }
        Item {
            visible: !shelf.count; width: parent.width; height: 190
            Column {
                anchors.centerIn: parent; spacing: 12; width: parent.width - 64
                Treasure { anchors.horizontalCenter: parent.horizontalCenter; width: 84; height: 84; art: 17 }
                Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; quiet: true; text: qsTr("The shore is empty. Write yourself something for later, or surprise someone") }
            }
        }
    }
}
