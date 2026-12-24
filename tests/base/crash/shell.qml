import QtQuick
import Quickshell
ShellRoot { Timer { interval: 300; running: true; onTriggered: Qt.exit(3) } }
