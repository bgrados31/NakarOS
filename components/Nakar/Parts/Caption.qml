import QtQuick

// The small label above a field or group of options.
Text {
    color: Theme.muted; font.family: Theme.cond; font.pixelSize: 12; font.weight: Font.DemiBold; font.letterSpacing: Theme.angular ? 1.5 : 0.4; font.capitalization: Theme.angular ? Font.AllUppercase : Font.MixedCase
}
