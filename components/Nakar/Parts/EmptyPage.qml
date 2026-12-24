import QtQuick

// A page with nothing to show: a large title and what can be done.
Column {
    id: empty
    property string title: ""
    property string line: ""
    spacing: 6
    Title { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: empty.title; size: 52; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 20; color: Theme.creamA(0.3) }
    Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; maximumLineCount: 4; elide: Text.ElideRight; text: empty.line; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 14 }
}
