import QtQuick
import Nakar.Parts

// Crop overlay on the photo: drag inside, corners, or edges. `ratio` 0 is free.
// `box` is in fractions of the photo: [x, y, width, height].
Item {
    id: crop
    property var box: [0, 0, 1, 1]
    property real ratio: 0               // width over height, in pixels
    readonly property real least: 0.06
    signal changed(var box)
    signal released()
    readonly property rect r: Qt.rect(box[0] * width, box[1] * height, box[2] * width, box[3] * height)
    // dim veil outside the crop
    component Veil: Rectangle { color: Theme.navA(0.68) }
    Veil { width: parent.width; height: crop.r.y }
    Veil { y: crop.r.y + crop.r.height; width: parent.width; height: parent.height - y }
    Veil { y: crop.r.y; width: crop.r.x; height: crop.r.height }
    Veil { x: crop.r.x + crop.r.width; y: crop.r.y; width: parent.width - x; height: crop.r.height }
    Rectangle {
        x: crop.r.x; y: crop.r.y; width: crop.r.width; height: crop.r.height
        color: "transparent"; border.width: 1.5; border.color: Qt.rgba(1, 1, 1, 0.85)
        Repeater { model: 2; Rectangle { required property int index; x: parent.width * (index + 1) / 3; width: 1; height: parent.height; color: Qt.rgba(1, 1, 1, 0.3) } }
        Repeater { model: 2; Rectangle { required property int index; y: parent.height * (index + 1) / 3; height: 1; width: parent.width; color: Qt.rgba(1, 1, 1, 0.3) } }
        MouseArea {
            anchors.fill: parent; cursorShape: Qt.SizeAllCursor; preventStealing: true
            property point from
            property var was
            onPressed: m => { from = mapToItem(crop, m.x, m.y); was = crop.box; }
            onPositionChanged: m => {
                if (!pressed) return;
                const p = mapToItem(crop, m.x, m.y);
                crop.changed([Math.max(0, Math.min(1 - was[2], was[0] + (p.x - from.x) / crop.width)), Math.max(0, Math.min(1 - was[3], was[1] + (p.y - from.y) / crop.height)), was[2], was[3]]);
            }
            onReleased: crop.released()
        }
    }
    // sx, sy: which edge moves (-1, 0, 1)
    function pull(was, sx, sy, dx, dy) {
        let l = was[0], t = was[1], rr = l + was[2], b = t + was[3];
        if (sx < 0) l = Math.max(0, Math.min(rr - least, l + dx)); if (sx > 0) rr = Math.min(1, Math.max(l + least, rr + dx));
        if (sy < 0) t = Math.max(0, Math.min(b - least, t + dy)); if (sy > 0) b = Math.min(1, Math.max(t + least, b + dy));
        if (ratio > 0) {
            const k = ratio * height / width;            // aspect ratio in fractions
            let w = rr - l, h = b - t;
            if (sx && (!sy || w / h > k)) h = w / k; else w = h * k;
            // stay inside bounds: shrink both dimensions together
            const roomW = sx < 0 ? rr : sx > 0 ? 1 - l : 1, roomH = sy < 0 ? b : sy > 0 ? 1 - t : 1, s = Math.min(1, roomW / w, roomH / h);
            w *= s; h *= s;
            if (sx < 0) l = rr - w; else if (sx > 0) rr = l + w; else { l = Math.max(0, Math.min(1 - w, (l + rr - w) / 2)); rr = l + w; }
            if (sy < 0) t = b - h; else if (sy > 0) b = t + h; else { t = Math.max(0, Math.min(1 - h, (t + b - h) / 2)); b = t + h; }
        }
        return [l, t, rr - l, b - t];
    }
    Repeater {
        model: [[-1, -1], [1, -1], [-1, 1], [1, 1], [0, -1], [0, 1], [-1, 0], [1, 0]]
        Item {
            id: grip
            required property var modelData
            readonly property int sx: modelData[0]
            readonly property int sy: modelData[1]
            readonly property bool corner: sx !== 0 && sy !== 0
            width: 36; height: 36
            x: crop.r.x + crop.r.width * (sx + 1) / 2 - 18; y: crop.r.y + crop.r.height * (sy + 1) / 2 - 18
            Rectangle {
                anchors.centerIn: parent; color: "#ffffff"; border.width: 1; border.color: Qt.rgba(0, 0, 0, 0.25)
                width: grip.corner ? 16 : grip.sx ? 6 : 26; height: grip.corner ? 16 : grip.sx ? 26 : 6; radius: Math.min(width, height) / 2
            }
            MouseArea {
                anchors.fill: parent; preventStealing: true
                cursorShape: grip.corner ? (grip.sx === grip.sy ? Qt.SizeFDiagCursor : Qt.SizeBDiagCursor) : grip.sx ? Qt.SizeHorCursor : Qt.SizeVerCursor
                property point from
                property var was
                onPressed: m => { from = mapToItem(crop, m.x, m.y); was = crop.box; }
                onPositionChanged: m => { if (pressed) { const p = mapToItem(crop, m.x, m.y); crop.changed(crop.pull(was, grip.sx, grip.sy, (p.x - from.x) / crop.width, (p.y - from.y) / crop.height)); } }
                onReleased: crop.released()
            }
        }
    }
}
