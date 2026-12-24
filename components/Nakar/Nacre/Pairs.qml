import QtQuick
import Nakar.Parts

// Sections in rows: ones in the same row have their title at the same height and end on the same line. If they do not fit, they stack.
// Pairs { Section { title: "Mouse"; … } Section { title: "Touchpad"; … } Section { whole: true; … } }
// Pair sections of similar length. For main content with a different kind of side panel, use Duo.
Item {
    id: pairs
    default property alias sections: box.data
    property real want: 380              // minimum width each one needs
    property int most: 2
    readonly property int n: Math.max(1, Math.min(most, Math.floor((width + Theme.gutter) / (want + Theme.gutter))))
    readonly property real one: Math.floor((width - Theme.gutter * (n - 1)) / n)
    function cell(whole) { return whole || n < 2 ? width : one; }
    // where each one starts and how tall its row is
    readonly property var plan: {
        const spots = [];
        let y = 0, col = 0, tall = 0, from = 0;
        const close = () => { for (let i = from; i < spots.length; i++) spots[i].h = spots[i].it.stretch === false ? spots[i].it.implicitHeight : tall; if (spots.length > from) y += tall + 24; from = spots.length; col = 0; tall = 0; };
        for (const it of box.children) {
            if (!it.visible || it.whole === undefined) continue;
            if (it.whole || col >= n) close();
            spots.push({ it: it, x: col < 1 ? 0 : col === n - 1 ? width - one : Math.round(col * (width + Theme.gutter) / n), y: y, h: 0 });
            tall = Math.max(tall, it.implicitHeight); col++;
            if (it.whole) close();
        }
        close();
        return { spots: spots, tall: Math.max(0, y - 24) };
    }
    onPlanChanged: place()
    Component.onCompleted: place()
    function place() { for (const s of plan.spots) { s.it.pairs = pairs; s.it.x = s.x; s.it.y = s.y; s.it.height = s.h; } }
    width: parent ? parent.width : 0
    height: plan.tall
    Item { id: box; width: parent.width; height: parent.height }
}
