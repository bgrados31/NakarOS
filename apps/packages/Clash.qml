import QtQuick
import Nakar.Parts

// When extracting, something already exists at the destination: choose what to do and optionally apply to the rest. Closing cancels.
Dialog {
    id: box
    property string path: ""
    property bool rest: false
    property var answer: null
    property bool single: false                  // no more conflicts: hide the checkbox
    function ask(p, cb, one) { path = p; single = !!one; rest = false; answer = cb; popup(); }
    title: qsTr("ALREADY EXISTS")
    subtitle: qsTr("\"%1\" is already in \"%2\".").arg(Format.baseName(path), Format.baseName(Format.parent(path)))
    enterAct: "both"
    buttons: [{ text: single ? qsTr("CANCEL") : qsTr("SKIP"), act: "skip" }, { text: qsTr("REPLACE"), act: "replace" }, { text: qsTr("KEEP BOTH"), act: "both", filled: true }]
    boxWidth: 520
    onChosen: act => { const cb = answer; answer = null; shown = false; if (cb) cb({ rule: act, all: rest }); }
    onClosed: { const cb = answer; answer = null; if (cb) cb(null); }
    Check { visible: !box.single; width: parent.width; text: qsTr("Apply to all conflicts"); checked: box.rest; tint: Theme.angular ? Theme.teal : Theme.red; onToggled: box.rest = !box.rest }
}
