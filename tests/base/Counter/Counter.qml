import QtQuick

Text {
    required property var nakar
    required property var options
    text: nakar.windows.count
    color: nakar.theme.colors.accent
    font { family: nakar.theme.font; pixelSize: 40 }
}
