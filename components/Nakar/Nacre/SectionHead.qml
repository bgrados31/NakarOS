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
    implicitWidth: name.x + name.implicitWidth + (count ? more.implicitWidth + 10 : 0) + extra.width
    // angular: a diamond, the words in small capitals and a line up to the end
    Rectangle { id: gem; visible: Theme.angular; x: 1; y: 10; width: 6; height: 6; rotation: 45; color: Theme.red }
    Rectangle { visible: Theme.angular; x: (more.visible ? more.x + more.width : name.x + name.width) + 12; y: 13; width: Math.max(0, heading.width - x - (extra.width > 0 ? extra.width + 12 : 0)); height: 1; color: Theme.creamA(0.1) }
    Say { id: name; x: Theme.angular ? 15 : 0; height: 26; verticalAlignment: Text.AlignVCenter; width: Math.min(implicitWidth, Math.max(0, heading.width - x - extra.width - (more.visible ? more.implicitWidth + 10 : 0))); title: !Theme.angular; size: Theme.angular ? 13 : 18; strong: 700; font.letterSpacing: Theme.angular ? 1.6 : 0; text: Theme.angular ? heading.text.toUpperCase() : heading.text }
    Say { id: more; visible: heading.count !== ""; anchors.left: name.right; anchors.leftMargin: 10; anchors.baseline: name.baseline; quiet: true; size: 13; text: heading.count }
    Row { id: extra; anchors.right: parent.right; y: Math.round(13 - height / 2); spacing: 4 }
}
