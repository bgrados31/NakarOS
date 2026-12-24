import QtQuick

// What the hovered button does. Attached to it with `shown`; `side`: "below", "above", or "left".
// Drawn above the entire window and never goes outside it.
Item {
    id: tip
    property string text: ""
    property bool shown: false
    property string side: "below"
    readonly property Item host: parent
    anchors.fill: parent
    onShownChanged: if (shown && text !== "") wait.restart(); else { wait.stop(); box.visible = false; }
    Timer {
        id: wait
        interval: 350
        onTriggered: {
            const win = tip.Window.contentItem;
            if (!win || !tip.host) return;
            box.parent = win;
            const p = tip.host.mapToItem(win, 0, 0), w = box.width, h = box.height;
            const x = tip.side === "left" ? p.x - w - 8 : p.x + tip.host.width / 2 - w / 2;
            const y = tip.side === "left" ? p.y + tip.host.height / 2 - h / 2 : tip.side === "above" ? p.y - h - 6 : p.y + tip.host.height + 6;
            box.x = Math.round(Math.max(4, Math.min(win.width - w - 4, x)));
            box.y = Math.round(y + h > win.height - 4 ? p.y - h - 6 : Math.max(4, y));
            box.visible = true;
        }
    }
    Rectangle {
        id: box
        visible: false
        z: 1000
        width: label.implicitWidth + 20; height: label.implicitHeight + 9
        radius: Theme.angular ? 0 : 11; color: Theme.panel; border.width: 1; border.color: Theme.creamA(0.16)
        Rectangle { visible: Theme.angular; width: 2; height: parent.height; color: Theme.red }
        Text { id: label; anchors.centerIn: parent; text: Theme.phrase(tip.text); color: Theme.cream; font.family: Theme.cond; font.pixelSize: 13; font.weight: Font.DemiBold; font.letterSpacing: Theme.angular ? 0.8 : 0.1 }
    }
    Component.onDestruction: box.destroy()
}
