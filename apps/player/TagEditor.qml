import QtQuick
import Nakar.Parts
import QtQuick.Dialogs
import Quickshell.Io

// Edit tags (E): title, artist, album, year, track, genre, and cover art. `nakar audio labels` writes them
// without touching the audio, checks the new file, and moves the old one to the trash.
Dialog {
    id: ed
    required property var win
    property string path: ""
    property var t: null              // tags.py read
    property string newCover: ""      // "" keep · a picture's path · "-" remove
    property bool saving: false
    readonly property bool stacked: width < 560
    title: qsTr("EDIT TAGS")
    subtitle: Format.baseName(path)
    boxWidth: 600
    busy: saving
    accept: saving ? qsTr("SAVING…") : qsTr("SAVE")
    canAccept: !!t && t.ok
    onAccepted: save()

    function open(p) {
        path = p; t = null; newCover = ""; error = ""; saving = false; shown = true;
        reader.command = win.nakar("audio", "labels", "read", p);
        reader.running = true;
    }
    property string savingPath: ""
    function save() {
        if (!t || !t.ok || saving) return;
        const want = { cover: newCover };
        fields.forEach(f => want[f.k] = f.input.text);
        saving = true; error = "";
        savingPath = path;
        win.swapPath = path;
        writer.command = win.nakar("audio", "labels", "write", path, JSON.stringify(want));
        writer.running = true;
    }
    property var fields: []

    Process {
        id: reader
        stdout: StdioCollector { onStreamFinished: { try { ed.t = JSON.parse(text.trim().split("\n").pop()); } catch (e) { ed.t = { ok: false, msg: qsTr("can't read") }; } if (!ed.t.ok) ed.error = qsTr("Can't read: %1").arg(ed.t.msg); ed.fill(); } }
    }
    Process {
        id: writer
        stdout: StdioCollector {
            onStreamFinished: {
                let r = { ok: false, msg: qsTr("couldn't save") };
                try { r = JSON.parse(text.trim().split("\n").pop()); } catch (e) {}
                ed.saving = false;
                if (!r.ok) { ed.win.swapPath = ""; ed.error = r.msg; return; }
                const p = ed.savingPath;
                ed.close();
                ed.win.tagsSaved(p, r.msg);
            }
        }
    }
    FileDialog {
        id: picker
        title: qsTr("Choose cover art")
        nameFilters: [qsTr("Images (*.jpg *.jpeg *.png *.webp)")]
        onAccepted: ed.newCover = decodeURIComponent(selectedFile.toString().replace("file://", ""))
    }
    function fill() {
        if (!t || !t.ok) return;
        fields.forEach(f => f.input.text = t[f.k] || "");
        if (fields.length) fields[0].input.forceActiveFocus();
    }

    // the cover beside the fields (above them in a narrow window): placed by hand, a Grid
    // does not take anchors
    Item {
        visible: !!ed.t && ed.t.ok
        width: parent.width
        height: ed.stacked ? coverCol.height + 18 + fieldsCol.height : Math.max(coverCol.height, fieldsCol.height)
        Column {
            id: coverCol
            width: ed.stacked ? parent.width : 150
            spacing: 8
            Rectangle {
                // above the fields in a narrow window: smaller when it is also low
                width: Math.min(ed.stacked ? Math.max(72, Math.min(150, ed.height * 0.2)) : 150, coverCol.width); height: width
                x: (coverCol.width - width) / 2
                color: Theme.navA(0.6); border.width: 1; border.color: Theme.creamA(0.2)
                Image {
                    id: coverImg
                    anchors { fill: parent; margins: 1 }
                    fillMode: Image.PreserveAspectCrop
                    visible: status === Image.Ready
                    source: ed.newCover === "-" ? "" : ed.newCover ? Format.url(ed.newCover)
                          : ed.t && ed.t.cover && ed.path === ed.win.loaded ? ed.win.cover : ""
                }
                Text {
                    anchors.centerIn: parent; width: parent.width - 16
                    visible: !coverImg.visible
                    horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
                    text: ed.t && !ed.t.coverOk ? qsTr("This format doesn't support cover art") : qsTr("No cover art")
                    font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 1; color: Theme.muted
                }
            }
            Flow {
                visible: !!ed.t && ed.t.coverOk
                width: Math.max(implicitWidth, 10); spacing: 8
                x: (coverCol.width - Math.min(coverCol.width, childrenRect.width)) / 2
                TextButton { text: qsTr("Change…"); onClicked: picker.open() }
                TextButton { text: qsTr("REMOVE"); visible: ed.newCover !== "-" && (!!ed.newCover || (ed.t && ed.t.cover)); onClicked: ed.newCover = "-" }
            }
        }
        Column {
            id: fieldsCol
            x: ed.stacked ? 0 : 168
            y: ed.stacked ? coverCol.height + 18 : 0
            width: ed.stacked ? parent.width : parent.width - 168
            spacing: 8
            Repeater {
                model: [{ k: "title", l: qsTr("TITLE") }, { k: "artist", l: qsTr("ARTIST") }, { k: "album", l: qsTr("ALBUM") },
                        { k: "date", l: qsTr("Year") }, { k: "track", l: qsTr("Track") }, { k: "genre", l: qsTr("GENRE") }]
                Column {
                    required property var modelData
                    required property int index
                    width: fieldsCol.width
                    spacing: 3
                    Component.onCompleted: { const f = ed.fields.slice(); f[index] = { k: modelData.k, input: input.input }; ed.fields = f; }
                    Text { text: modelData.l; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 1.5; color: Theme.muted }
                    TextField { id: input; width: parent.width; height: 32; onAccepted: ed.save(); onCancelled: ed.close() }
                }
            }
        }
    }
}
