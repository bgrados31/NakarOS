import QtQuick
import Nakar.Parts
import Nakar.Nacre
import "Layout.js" as Layout

// Files in NakarOS: large icons in cards with each group's name above, or a list inside its panel. In both, the left
// and right edges match the window (Theme.rim), and cards fill the width.
Field {
    id: grid
    property string mode: "cards"            // cards | list | columns (names only; the panel is supplied by the column layout)
    readonly property bool rows: mode !== "cards"
    readonly property bool listed: mode === "list" && flat.length > 0
    readonly property real zoom: app.zoom
    readonly property var cols: Layout.columns(cardW)
    readonly property int most: Math.max(60, width - 2 * Theme.rim)
    readonly property int icon: Math.round(Math.min(88 * zoom, most - 24))
    // in a narrow window, two per row as long as they fit
    readonly property int half: Math.floor((most - Theme.gutter) / 2)
    readonly property Columns sets: Columns { width: grid.most; want: Math.min(grid.icon + 72, grid.icon + 24 <= grid.half ? grid.half : grid.most) }
    pad: mode === "columns" ? 8 : rows ? Theme.rim + 8 : Theme.rim
    edge: Theme.rim
    centered: false
    cardW: rows ? Math.max(80, width - 2 * pad) : sets.w
    cardH: mode === "columns" ? 36 : rows ? Math.round(44 * zoom) : icon + 68
    colGap: rows ? 0 : sets.gap
    rowGap: rows ? 0 : Theme.gutter
    leadH: mode === "list" ? 44 : 0
    titleH: rows ? 0 : 38
    groupGap: rows ? 0 : 24
    cell: rows ? rowSlot : iconSlot
    heading: rows ? null : title
    ground: Slab {
        objectName: "wide"
        visible: grid.listed
        radius: 26; x: Theme.rim; y: grid.headroom + grid.aboveH; width: grid.most; height: grid.contentH - grid.footroom - y + 8
    }
    Component { id: iconSlot; Slot { id: i; field: grid; IconCell { app: grid.app; entry: i.entry; size: grid.icon } } }
    Component { id: rowSlot; Slot { id: r; field: grid; RowCell { app: grid.app; entry: r.entry; cols: grid.mode === "list" ? grid.cols : null } } }
    Component {
        id: title
        SectionHead {
            required property var modelData
            visible: modelData.title !== ""
            x: modelData.x; y: modelData.y; width: grid.most
            text: Theme.phrase(modelData.title); count: modelData.count + (modelData.more ? "+" : "")
        }
    }
}
