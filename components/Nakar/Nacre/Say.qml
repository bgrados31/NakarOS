import QtQuick
import Nakar.Parts

// Text. `quiet`, secondary; `title`, in the headline font.
Text {
    property real size: 14
    property bool title: false
    property bool quiet: false
    property int strong: title ? 700 : 520
    readonly property bool cut: title && Theme.angular    // the headline fonts of angular themes are narrow, in capitals and of one weight
    textFormat: Text.PlainText
    elide: Text.ElideRight
    color: quiet ? Theme.muted : Theme.cream
    font { family: title ? Theme.display : Theme.ui; pixelSize: cut ? Math.round(size * 1.3) : size; weight: cut ? Font.Normal : strong; capitalization: cut ? Font.AllUppercase : Font.MixedCase }
}
