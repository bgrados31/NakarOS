import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Making a wallpaper (a photo, and another for the night if wanted) or a lock screen, seeing it while choosing.
Dialog {
    id: box
    required property var app
    property string kind: "wallpaper"
    readonly property bool lock: kind === "lock"
    property string day: ""
    property string night: ""
    property string place: "center"
    property real size: 1
    property bool stack: false
    property bool tinted: false
    property bool bare: false
    property real veil: 0.2
    readonly property var style: ({ clock: { place: place, size: size, stack: stack, color: tinted ? "accent" : "white" }, veil: veil, card: bare ? "bare" : "card" })
    function begin(k) { kind = k; day = night = ""; place = "center"; size = 1; stack = tinted = bare = false; veil = 0.2; error = ""; name.text = k === "lock" ? qsTr("My lock screen") : ""; popup(); if (k === "lock") name.focusAll(); }
    function choose(which) {
        app.chooser.files(app.homeDir, l => { box[which] = l[0]; if (which === "day" && !name.text) name.text = Format.stem(l[0]).replace(/[-_]+/g, " ").slice(0, 40); }, { title: qsTr("Choose a photo"), filters: [{ name: qsTr("Images"), globs: ["*.jpg", "*.jpeg", "*.png", "*.webp"] }] });
    }
    title: lock ? qsTr("Create a lock screen") : qsTr("Add a wallpaper")
    boxWidth: lock ? 960 : 520
    readonly property bool split: lock && width >= 860
    accept: qsTr("Save")
    canAccept: name.text.trim() !== "" && (lock || day !== "") && !busy
    onAccepted: {
        busy = true; error = "";
        const what = Object.assign({ name: name.text.trim(), day: day, night: night }, lock ? style : {});
        app.run(app.nakar("desktop", "gallery", "create", kind), r => { busy = false; shown = false; app.reload(); app.page = kind; app.opened = { kind: r.kind, id: r.id, own: true }; }, what, e => { busy = false; error = e.replace(/^Error: /, ""); });
    }
    component Photo: Item {
        id: spot
        property string file: ""
        property string label: ""
        property string which: "day"
        width: (parent.width - 12) / 2; height: Math.max(88, Math.round(width * 9 / 16))
        activeFocusOnTab: true
        Accessible.role: Accessible.Button; Accessible.name: label
        Keys.onReturnPressed: box.choose(which)
        Keys.onSpacePressed: box.choose(which)
        RoundImage { anchors.fill: parent; radius: Theme.r(16); pixels: 480; source: spot.file ? Format.url(spot.file) : "" }
        Rectangle { anchors.fill: parent; radius: Theme.r(16); color: "transparent"; border { width: spot.activeFocus ? 3 : 1; color: spot.activeFocus || press.containsMouse ? Theme.red : Theme.creamA(0.16) } }
        Column {
            visible: !spot.file; anchors.centerIn: parent; width: parent.width - 16; spacing: 8
            VIcon { anchors.horizontalCenter: parent.horizontalCenter; name: spot.which === "day" ? "sun" : "moon"; size: 24; color: Theme.accentText }
            Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; maximumLineCount: 2; size: 13; text: spot.label }
        }
        MouseArea { id: press; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: box.choose(spot.which) }
        RoundButton { visible: !!spot.file && (spot.which === "night" || box.lock); anchors { right: parent.right; top: parent.top; margins: 8 } size: 28; soft: true; icon: "close"; tip: qsTr("Remove"); onClicked: box[spot.which] = "" }
    }
    Item {
        width: parent.width; height: box.split ? Math.max(sees.height, picks.height) : sees.height + (box.lock ? picks.height + 12 : 0)
    Column {
        id: sees
        width: box.split ? Math.round((parent.width - 24) / 2) : parent.width; spacing: 12
        LockScene { visible: box.lock; x: Math.round((parent.width - width) / 2); width: Math.min(parent.width, Math.max(160, Math.round(box.app.height * 0.36 * 16 / 9))); height: implicitHeight; radius: Theme.r(16); style: box.style; pal: box.app.pal; dark: box.app.dark; person: "Ana"; back: box.app.dark && box.night || box.day || box.app.back } // untranslated
        TextField { id: name; width: parent.width; hint: qsTr("Name"); input.maximumLength: 40; onAccepted: if (box.canAccept) box.accepted(); onCancelled: box.close() }
        Row {
            width: parent.width; spacing: 12
            Photo { which: "day"; file: box.day; label: box.lock ? qsTr("Your wallpaper, or choose a photo") : qsTr("Choose a photo") }
            Photo { which: "night"; file: box.night; label: qsTr("Another for the night, if you like") }
        }
    }
        Column {
            id: picks
            visible: box.lock
            x: (box.split ? sees.width + 24 : 0) - 10; y: box.split ? 0 : sees.height + 12; width: parent.width - x + 10
            FieldRow { text: qsTr("Clock"); Segments { options: [{ id: "center", label: qsTr("Center") }, { id: "top", label: qsTr("Top") }, { id: "left", label: qsTr("Left") }, { id: "corner", label: qsTr("Corner") }]; current: box.place; onPicked: id => box.place = id } }
            FieldRow { text: qsTr("Clock size"); Segments { even: true; options: [{ id: "0.7", label: qsTr("Small") }, { id: "1", label: qsTr("Medium") }, { id: "1.4", label: qsTr("Large") }, { id: "1.8", label: qsTr("Huge") }]; current: String(box.size); onPicked: id => box.size = Number(id) } }
            FieldRow { text: qsTr("Darken the photo"); Segments { even: true; options: [{ id: "0", label: qsTr("No", "amount") }, { id: "0.2", label: qsTr("A little") }, { id: "0.45", label: qsTr("Quite") }]; current: String(box.veil); onPicked: id => box.veil = Number(id) } }
            Toggle { text: qsTr("Hours over minutes"); on: box.stack; onToggled: box.stack = !box.stack }
            Toggle { text: qsTr("Clock in the theme’s color"); on: box.tinted; onToggled: box.tinted = !box.tinted }
            Toggle { text: qsTr("No card behind the password"); on: box.bare; onToggled: box.bare = !box.bare }
        }
    }
}
