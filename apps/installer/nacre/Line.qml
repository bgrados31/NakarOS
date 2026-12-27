// Text of the installer.
import QtQuick
import Nakar.Nacre
import "Ink.js" as Ink

Say { color: quiet ? Ink.dim : Ink.foam; strong: title ? 700 : 560; size: 15 }
