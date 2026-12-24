import QtQuick
import Nakar.Parts

// Text. `quiet`, secondary; `title`, in the headline font.
Text {
    property real size: 14
    property bool title: false
    property bool quiet: false
    property int strong: title ? 700 : 520
    textFormat: Text.PlainText
    elide: Text.ElideRight
    color: quiet ? Theme.muted : Theme.cream
    font { family: title ? Theme.display : Theme.ui; pixelSize: size; weight: strong }
}
