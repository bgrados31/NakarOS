import QtQuick
import Nakar.Parts

// A section title. Starts right where its content does and leaves the same gap underneath; `count` follows it, softer.
Item {
    id: heading
    property string text: ""
    property string count: ""
    property alias tools: extra.data     // on the right: "See all", sort…
    readonly property alias words: name
    objectName: "edge"
    height: 38
    implicitWidth: name.implicitWidth + (count ? more.implicitWidth + 10 : 0) + extra.width
    Say { id: name; height: 26; verticalAlignment: Text.AlignVCenter; width: Math.min(implicitWidth, Math.max(0, heading.width - extra.width - (more.visible ? more.implicitWidth + 10 : 0))); title: true; size: 18; text: heading.text }
    Say { id: more; visible: heading.count !== ""; anchors.left: name.right; anchors.leftMargin: 10; anchors.baseline: name.baseline; quiet: true; size: 13; text: heading.count }
    Row { id: extra; anchors.right: parent.right; y: Math.round(13 - height / 2); spacing: 4 }
}
