import QtQuick

// Small window over the app, with two buttons or those in `buttons` ({ text, act, filled }), emitted through `chosen`.
// `popup()` opens it and grabs the keyboard: Enter accepts. Esc, CANCEL, or clicking outside closes it, unless `busy`.
// Its content scrolls if it does not fit.
Item {
    id: dialog
    default property alias content: body.data
    property bool shown: false
    property bool busy: false
    property string title: ""
    property string subtitle: ""
    property string error: ""
    property string accept: qsTr("OK")
    property bool canAccept: true
    property real boxWidth: 460
    property var buttons: null
    property string enterAct: ""         // with `buttons`, the one Enter triggers
    signal accepted()
    signal chosen(string act)
    signal closed()
    function popup() { shown = true; keys.forceActiveFocus(); }
    function close() { if (!busy) shown = false }
    anchors.fill: parent
    visible: shown
    z: 800
    onShownChanged: if (!shown) closed()
    Item {
        id: keys
        function go() { if (dialog.busy) return; if (dialog.buttons) dialog.chosen(dialog.enterAct); else if (dialog.canAccept) dialog.accepted(); }
        Keys.onReturnPressed: go()
        Keys.onEnterPressed: go()
        Keys.onEscapePressed: dialog.close()
    }
    Rectangle { anchors.fill: parent; color: Theme.dark ? Qt.rgba(0, 0, 0, 0.6) : Theme.fade(Theme.cream, 0.35) }
    MouseArea { anchors.fill: parent; hoverEnabled: true; onClicked: dialog.close(); onWheel: w => w.accepted = true }
    Rectangle {
        anchors.centerIn: parent
        readonly property real pad: dialog.width < 360 ? 14 : Theme.angular ? 22 : 26
        width: Math.min(dialog.boxWidth, dialog.width - 24); height: Math.min(col.implicitHeight + 2 * pad, dialog.height - 24)
        radius: Theme.angular ? 0 : 28; color: Theme.panel; border.width: 1; border.color: Theme.creamA(Theme.angular ? 0.14 : 0.08)
        MouseArea { anchors.fill: parent }
        Rectangle { visible: Theme.angular; width: parent.width; height: 3; color: Theme.red; z: 2 }
        Flickable {
            id: flick
            anchors.fill: parent; anchors.margins: parent.pad
            contentHeight: col.implicitHeight
            clip: true; boundsBehavior: Flickable.StopAtBounds
            Column {
                id: col
                width: flick.width
                spacing: 14
                Title {
                    width: parent.width
                    text: Theme.phrase(dialog.title); color: Theme.cream; size: 34
                    fontSizeMode: Text.HorizontalFit; minimumPixelSize: 16
                }
                Text {
                    visible: text !== ""
                    width: parent.width; wrapMode: Text.WrapAtWordBoundaryOrAnywhere; maximumLineCount: 2; elide: Text.ElideRight
                    text: dialog.subtitle; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13
                }
                Item { id: body; width: parent.width; height: childrenRect.height }
                Text {
                    visible: text !== ""
                    width: parent.width; wrapMode: Text.Wrap
                    text: dialog.error; color: Qt.lighter(Theme.danger, 1.15); font.family: Theme.ui; font.pixelSize: 13
                }
                Row {
                    id: feet
                    readonly property var all: dialog.buttons || [{ text: qsTr("CANCEL"), act: "\u0000no" }, { text: dialog.accept, act: "\u0000yes", filled: true }]
                    // if they do not all fit whole, they share the width
                    readonly property real natural: { let w = 0; for (let i = 0; i < these.count; i++) { const b = these.itemAt(i); if (b) w += b.implicitWidth + spacing; } return w - spacing; }
                    readonly property real most: natural <= col.width ? col.width : (col.width - (all.length - 1) * spacing) / Math.max(1, all.length)
                    anchors.right: parent.right; spacing: 10
                    Repeater {
                        id: these
                        model: feet.all
                        TextButton {
                            required property var modelData
                            width: Math.min(implicitWidth, feet.most)
                            text: modelData.text; filled: !!modelData.filled
                            enabled: !dialog.busy && (modelData.act !== "\u0000yes" || dialog.canAccept)
                            onClicked: modelData.act === "\u0000no" ? dialog.close() : modelData.act === "\u0000yes" ? dialog.accepted() : dialog.chosen(modelData.act)
                        }
                    }
                }
            }
        }
    }
}
