import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Sharing something with friends: with whom, and what is new when they already had it.
Dialog {
    id: box
    required property var app
    property var piece: null
    property var chosenOnes: []
    readonly property var friends: app.circle.friends.filter(f => f.bond === "friend")
    readonly property bool before: !!piece && !!piece.shared
    function begin(p) {
        const old = app.circle.shares.find(s => s.kind === p.kind && s.id === p.id);
        piece = p; error = notes.text = "";
        chosenOnes = old ? old.to : friends.length === 1 ? [friends[0].id] : [];
        popup();
    }
    title: before ? qsTr("Send your changes") : qsTr("Share with your friends")
    subtitle: piece ? piece.name : ""
    boxWidth: 480
    accept: before ? qsTr("Send") : qsTr("Share")
    canAccept: chosenOnes.length > 0
    onAccepted: { shown = false; app.lend(piece, chosenOnes, notes.text.trim()); }
    Column {
        width: parent.width; spacing: 12
        Column {
            x: -10; width: parent.width + 20
            Repeater {
                model: box.friends
                Toggle {
                    required property var modelData
                    text: modelData.name; hint: modelData.user ? "@" + modelData.user : "" // untranslated
                    on: box.chosenOnes.includes(modelData.id)
                    onToggled: box.chosenOnes = on ? box.chosenOnes.filter(i => i !== modelData.id) : box.chosenOnes.concat([modelData.id])
                }
            }
        }
        TextField { id: notes; width: parent.width; hint: box.before ? qsTr("What’s new? (optional)") : qsTr("Say something about it (optional)"); input.maximumLength: 500; onAccepted: if (box.canAccept) box.accepted(); onCancelled: box.close() }
        Say { width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 13; lineHeight: 1.2; text: qsTr("Only the ones you choose will be able to see it and get it.") }
    }
}
