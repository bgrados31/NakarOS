import QtQuick
import Nakar.Parts

// One line of text in the face's hand; `big` in the font of the titles.
Text {
    property bool big: false
    elide: Text.ElideRight; textFormat: Text.PlainText
    color: Theme.cream
    font.family: big ? Theme.display : Theme.ui
}
