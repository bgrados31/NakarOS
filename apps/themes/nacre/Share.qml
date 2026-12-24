import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre

// Publishing in the gallery. First who signs it and what it is; then the file is left ready and the page to upload it opens.
Dialog {
    id: box
    required property var app
    property var piece: null
    property var done: null              // what `publish` answered
    function begin(p) { piece = p; done = null; error = ""; mine.on = false; about.text = p.about || ""; author.text = p.author || ""; popup(); author.focusAll(); }
    title: done ? qsTr("It’s ready to upload") : qsTr("Share in the gallery")
    subtitle: done ? "" : qsTr("Anyone will be able to see it and get it.")
    boxWidth: 480
    buttons: done ? [{ text: qsTr("Close"), act: "close" }, { text: qsTr("Open the page"), act: "open", filled: true }] : null
    enterAct: "open"
    accept: qsTr("Continue")
    canAccept: author.text.trim() !== "" && about.text.trim() !== "" && mine.on && !busy
    onAccepted: {
        busy = true; error = "";
        app.run(app.nakar("desktop", "gallery", "publish", piece.kind, piece.id), r => { busy = false; done = r; app.reload(); }, { author: author.text.trim(), about: about.text.trim() }, e => { busy = false; error = e.replace(/^Error: /, ""); });
    }
    onChosen: a => {
        if (a === "open") { Quickshell.execDetached(["xdg-open", done.url]); Quickshell.execDetached(app.nakar("show", done.path)); }
        close();
    }
    Column {
        visible: !box.done
        width: parent.width; spacing: 12
        TextField { id: author; width: parent.width; hint: qsTr("How you want to sign it"); input.maximumLength: 40; onAccepted: about.focusAll(); onCancelled: box.close() }
        TextField { id: about; width: parent.width; hint: qsTr("What it is, in one sentence"); input.maximumLength: 200; onAccepted: if (box.canAccept) box.accepted(); onCancelled: box.close() }
        Toggle { id: mine; x: -10; width: parent.width + 20; text: qsTr("The images are mine or free to share"); hint: qsTr("Art from games, films, or brands isn’t allowed. You can still use it on your computer."); onToggled: on = !on }
    }
    Column {
        visible: !!box.done
        width: parent.width; spacing: 12
        Repeater {
            model: [qsTr("1. Sign in to GitHub on the page that opens. It’s free."), qsTr("2. Drag the file that you’ll see selected in Files into the box."), qsTr("3. Send it. It’s checked on its own and published once it’s approved.")]
            Say { required property string modelData; width: parent.width; wrapMode: Text.Wrap; lineHeight: 1.2; text: modelData }
        }
        Say { width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 13; text: box.done ? qsTr("The file: %1 (%2)").arg(Format.pretty(box.done.path, box.app.homeDir)).arg(Format.human(box.done.size)) : "" }
        Notice { visible: !!box.done && box.done.code === true; icon: "info"; ink: Theme.gold; text: qsTr("It includes code, so someone will have to read it first and it may take longer.") }
    }
}
