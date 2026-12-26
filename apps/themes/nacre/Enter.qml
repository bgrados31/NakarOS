import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import Nakar.Nacre

// Coming in to Social, one question at a time: who one is, in the page of Google or GitHub; the first time, a name, a username and a PIN; the others,
// only the PIN. The twelve words do without all that.
Dialog {
    id: box
    required property var app
    property string step: "web"          // web | new | pin | lost | words | kept
    property string code: ""
    property string link: ""
    property string known: ""            // the username that account already has
    property string words: ""
    property bool again: false           // starting over with an account whose PIN was forgotten
    property bool copied: false
    function begin() { reset("web"); popup(); web.running = true; }
    function restore() { reset("words"); popup(); one.focusAll(); }
    function show(w) { reset("kept"); words = w; popup(); }
    function reset(s) { step = s; error = code = link = known = words = name.text = user.text = pin.text = one.text = ""; again = copied = busy = false; }
    function write(a, b, c) { if (step === "new") { name.text = a; user.text = b; pin.text = c; } else one.text = a; accepted(); }
    function fail(e) { busy = false; error = e.replace(/^Error: /, ""); }
    function came(r) {
        known = r.user || ""; name.text = r.name || "";
        if (known) { step = "pin"; one.focusAll(); } else { step = "new"; name.focusAll(); } // untranslated
        popup_();
    }
    function popup_() { const f = step === "new" ? name : one; Qt.callLater(() => f.focusAll()); }
    function send(order, said, then) { busy = true; error = ""; app.run(app.nakar("desktop", "social", order), r => { busy = false; app.gather(() => app.meet()); then(r); }, said, e => fail(e)); }
    onClosed: { web.running = false; one.text = pin.text = words = ""; }

    title: step === "web" ? qsTr("Sign in") : step === "pin" ? qsTr("Hello again") : step === "lost" ? qsTr("Forgot your PIN?") : step === "words" ? qsTr("Your twelve words") : step === "kept" ? qsTr("Keep these twelve words") : qsTr("How your friends will see you")
    subtitle: step === "pin" ? "@" + known : "" // untranslated
    boxWidth: 480
    accept: step === "new" ? qsTr("Create it") : qsTr("Continue")
    canAccept: !busy && (step === "new" ? !!name.text.trim() && !!user.text.trim() && pin.text.trim().length >= 6 : one.text.trim() !== "")
    buttons: step === "web" ? (link ? [{ text: qsTr("Close"), act: "close" }, { text: qsTr("Open the page"), act: "open", filled: true }] : [{ text: qsTr("Close"), act: "close" }])
        : step === "kept" ? [{ text: copied ? qsTr("Copied") : qsTr("Copy them"), act: "copy" }, { text: qsTr("I’ve kept them"), act: "close", filled: true }]
        : step === "lost" ? [{ text: qsTr("Start over"), act: "over" }, { text: qsTr("Use my words"), act: "words", filled: true }]
        : step === "pin" ? [{ text: qsTr("I forgot it"), act: "lost" }, { text: qsTr("Continue"), act: "go", filled: true }] : null
    enterAct: step === "web" ? "open" : step === "pin" ? "go" : step === "lost" ? "words" : "copy"
    onChosen: a => {
        if (a === "open") { if (link) Quickshell.execDetached(["xdg-open", link]); }
        else if (a === "copy") { copier.text(words); copied = true; }
        else if (a === "lost") { error = ""; step = "lost"; }
        else if (a === "words") restore();
        else if (a === "over") { again = true; user.text = known; error = ""; step = "new"; popup_(); }
        else if (a === "go") { if (canAccept) accepted(); }
        else close();
    }
    onAccepted: {
        if (step === "new") send("create", { name: name.text.trim(), user: user.text.trim(), pin: pin.text.trim(), again: again }, r => { words = r.words; step = "kept"; });
        else if (step === "pin") send("open", { pin: one.text }, r => { shown = false; app.say(qsTr("Hello again, %1").arg(r.name)); });
        else send("restore", { words: one.text }, r => { shown = false; app.say(qsTr("Hello again, %1").arg(r.name)); });
    }
    Copier { id: copier }
    Process {
        id: web
        property string err: ""
        command: box.app.nakar("desktop", "social", "enter")
        onStarted: err = ""
        stdout: SplitParser { onRead: l => { let r; try { r = JSON.parse(l); } catch (e) { return; } if (r.link) { box.code = r.code; box.link = r.link; box.chosen("open"); } else if (r.ok) box.came(r); } }
        stderr: StdioCollector { onStreamFinished: { web.err = text.trim(); if (web.err && box.shown && box.step === "web") { box.code = box.link = ""; box.fail(web.err); } } }
    }
    Column {
        width: parent.width; spacing: 12
        Say {
            visible: text !== ""
            width: parent.width; wrapMode: Text.Wrap; lineHeight: 1.2
            text: box.step === "web" ? (box.link ? qsTr("Sign in with Google or GitHub on the page that has opened, and check that it shows this same code.") : box.error ? "" : qsTr("Getting ready…"))
                : box.step === "pin" ? qsTr("Write your PIN to bring your friends and your themes back to this computer.")
                : box.step === "lost" ? qsTr("With your twelve words you come back without losing anything. If you don’t have them either, you can start over with the same username, but you’ll have to add your friends again.")
                : box.step === "words" ? qsTr("Write them in order, separated by spaces.")
                : box.step === "kept" ? qsTr("If one day you forget your PIN, they’re the only way back. Write them down somewhere safe and don’t give them to anyone. You can see them again in Social.") : ""
        }
        Say { visible: box.step === "web" && box.code !== ""; width: parent.width; horizontalAlignment: Text.AlignHCenter; title: true; size: 34; text: box.code }
        Rectangle {
            visible: box.step === "kept"
            width: parent.width; height: secret.height + 28; radius: Theme.r(14); color: Theme.creamA(0.06)
            Text { id: secret; x: 14; y: 14; width: parent.width - 28; wrapMode: Text.Wrap; lineHeight: 1.3; text: box.words; color: Theme.cream; font.family: "monospace"; font.pixelSize: 14 }
        }
        TextField { id: name; visible: box.step === "new"; width: parent.width; hint: qsTr("Your name"); input.maximumLength: 40; onAccepted: user.focusAll(); onCancelled: box.close() }
        TextField { id: user; visible: box.step === "new"; width: parent.width; hint: qsTr("Your username, so they can find you"); input.maximumLength: 21; onAccepted: pin.focusAll(); onCancelled: box.close() }
        TextField { id: pin; visible: box.step === "new"; width: parent.width; hint: qsTr("A PIN with at least 6 characters"); input.maximumLength: 64; onAccepted: if (box.canAccept) box.accepted(); onCancelled: box.close() }
        Say { visible: box.step === "new"; width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 13; lineHeight: 1.2; text: qsTr("The PIN locks what is yours and isn’t kept anywhere, so you’ll be asked for it on another computer.") }
        TextField { id: one; visible: box.step === "pin" || box.step === "words"; width: parent.width; hint: box.step === "pin" ? qsTr("Your PIN") : ""; input.echoMode: box.step === "pin" ? TextInput.Password : TextInput.Normal; input.maximumLength: 300; onAccepted: if (box.canAccept) box.accepted(); onCancelled: box.close() }
    }
}
