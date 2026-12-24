import QtQuick

// A slot on the page (Field): shows the file that belongs there based on scroll position. Its content, `body`, uses `entry`.
Item {
    id: slot
    required property int index
    required property var field
    default property Component body
    readonly property int fi: field.first + ((index - field.first) % field.pool + field.pool) % field.pool
    readonly property var now: { field.rev; return field.flat[fi] || null; }
    property var entry: null            // the last one it had: a card is never left without a file
    onNowChanged: if (now) entry = now
    Component.onCompleted: if (now) entry = now
    visible: !!now
    x: { field.rev; return entry ? field.xOf(entry.col) : 0; }
    y: { field.rev; return entry ? entry.y : 0; }
    width: field.cardW; height: field.cardH
    Loader { anchors.fill: parent; active: !!slot.entry; sourceComponent: slot.body }
}
