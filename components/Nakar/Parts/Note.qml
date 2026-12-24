import QtQuick

// Centered gray message: empty folder, unreadable file.
Text {
    width: Math.min(implicitWidth, parent ? parent.width - 32 : implicitWidth)
    anchors.centerIn: parent
    wrapMode: Text.WordWrap; horizontalAlignment: Text.AlignHCenter
    color: Theme.muted; font.family: Theme.ui; font.pixelSize: 15; font.weight: Font.DemiBold; font.letterSpacing: Theme.angular ? 2 : 0.3
}
