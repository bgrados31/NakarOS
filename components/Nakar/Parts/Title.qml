import QtQuick

// Large title. `size` is tuned for a tall, condensed font; with other fonts it shrinks and becomes bold.
Text {
    property real size: 40
    color: Theme.white
    font.family: Theme.display
    font.pixelSize: Theme.angular ? size : Math.round(size * 0.68)
    font.weight: Theme.angular ? Font.Normal : Font.Bold
    font.capitalization: Theme.angular ? Font.AllUppercase : Font.MixedCase
    elide: Text.ElideRight
}
