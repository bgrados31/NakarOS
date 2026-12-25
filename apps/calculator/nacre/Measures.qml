import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Units: enter a value and see it in every unit of its category at once.
Item {
    id: page
    required property var app
    property bool wide: false
    property Menu menu: null
    readonly property var icons: ({ length: "ruler", weight: "weight", temperature: "thermo", volume: "beaker", surface: "area", speed: "speed", time: "clock", data: "drive" })
    readonly property var unit: app.kind ? app.kind.units.find(u => u.id === app.unit) : null
    readonly property real sideW: wide ? 208 : 0
    onVisibleChanged: if (visible) amount.forceActiveFocus()

    component KindRow: Item {
        id: row
        property var kind: null
        readonly property bool on: !!page.app.kind && kind.id === page.app.kind.id
        height: 44
        Accessible.role: Accessible.PageTab; Accessible.name: kind.name
        Rectangle { anchors.fill: parent; radius: Theme.r(18); color: row.on ? Theme.fade(Theme.red, Theme.dark ? 0.26 : 0.18) : Theme.creamA(mouse.containsMouse ? 0.07 : 0) }
        VIcon { x: 12; anchors.verticalCenter: parent.verticalCenter; name: page.icons[row.kind.id] || "ruler"; size: 20; color: row.on ? Theme.accentText : Theme.cream }
        Say { x: 44; width: parent.width - x - 12; anchors.verticalCenter: parent.verticalCenter; text: row.kind.name; strong: row.on ? 660 : 520; color: row.on ? Theme.accentText : Theme.cream }
        MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { page.app.setKind(row.kind.id); amount.forceActiveFocus(); } }
    }

    Item {
        id: side
        objectName: "panel"
        visible: page.wide
        x: Theme.rim; y: Theme.under; width: page.sideW; height: parent.height - y - Theme.rim
        Slab { anchors.fill: parent; radius: Theme.r(26); objectName: "" }
        ListView {
            id: sideList
            anchors.fill: parent; anchors.margins: 8; clip: true; spacing: 2; boundsBehavior: Flickable.StopAtBounds
            model: page.app.kinds
            delegate: KindRow { required property var modelData; kind: modelData; width: sideList.width }
        }
    }

    Flickable {
        id: flick
        x: Theme.rim + (page.wide ? page.sideW + Theme.rim : 0); width: parent.width - x - Theme.rim; height: parent.height
        contentHeight: col.height + Theme.under + Theme.rim
        clip: true; boundsBehavior: Flickable.StopAtBounds
        Column {
            id: col
            y: Theme.under; width: flick.width; spacing: Theme.gutter
            // in narrow mode, categories sit in a scrollable row
            Item {
                visible: !page.wide; width: parent.width; height: 44; objectName: "wide"
                Slab { anchors.fill: parent; radius: Theme.r(22); objectName: "" }
                Flickable {
                    id: strip
                    anchors.fill: parent; anchors.margins: 4; contentWidth: tabs.implicitWidth; clip: true; boundsBehavior: Flickable.StopAtBounds
                    Segments {
                        id: tabs
                        height: parent.height; compact: true
                        options: page.app.kinds.map(k => ({ id: k.id, label: k.name, icon: page.icons[k.id] || "ruler" }))
                        current: page.app.kind ? page.app.kind.id : ""
                        onPicked: id => { page.app.setKind(id); amount.forceActiveFocus(); }
                    }
                }
            }
            Item {
                width: parent.width; height: 104; objectName: "wide"
                Slab { anchors.fill: parent; radius: Theme.r(26); objectName: ""; focused: amount.activeFocus }
                TextInput {
                    id: amount
                    x: 20; width: pick.x - x - 12; anchors.verticalCenter: parent.verticalCenter
                    clip: true; selectByMouse: true; maximumLength: 60
                    color: Theme.cream; selectionColor: Theme.fade(Theme.red, 0.28); selectedTextColor: Theme.cream
                    font { family: Theme.display; weight: 640; pixelSize: flick.width < 420 ? 28 : 38 }
                    text: page.app.amount
                    onTextEdited: { const at = cursorPosition; page.app.amount = page.app.tidy(text); text = page.app.amount; cursorPosition = at; }
                    onActiveFocusChanged: if (activeFocus) selectAll()
                    Keys.onEscapePressed: { page.app.amount = ""; text = ""; }
                    Accessible.name: qsTr("Amount")
                    Say { visible: amount.text === ""; anchors.fill: parent; verticalAlignment: Text.AlignVCenter; title: true; size: amount.font.pixelSize; strong: 640; color: Theme.creamA(0.28); text: "0" }
                }
                RoundButton {
                    id: pick
                    anchors.right: parent.right; anchors.rightMargin: 20; anchors.verticalCenter: parent.verticalCenter
                    size: 40; soft: true; icon: "chev"; iconSize: 14
                    label: page.unit ? (flick.width < 420 ? page.unit.symbol : page.unit.name) : ""; tip: qsTr("Change unit")
                    onClicked: page.menu.openFrom(pick, page.app.kind.units.map(u => ({ label: u.name, act: u.id, key: u.symbol, on: u.id === page.app.unit })), true)
                }
            }
            Item { width: 1; height: Math.max(0, 24 - 2 * Theme.gutter) }
            SectionHead { width: parent.width; text: qsTr("Is the same as"); height: 26 }
            Columns { id: grid; width: flick.width; want: 210 }
            Item {
                width: parent.width; height: grid.tall(cells.count, 88)
                Repeater {
                    id: cells
                    model: page.app.kind ? page.app.kind.units.filter(u => u.id !== page.app.unit) : []
                    Slab {
                        id: cell
                        required property var modelData
                        required property int index
                        readonly property var value: page.app.measured[modelData.id] || null
                        x: grid.cellX(index); y: grid.cellY(index, 88); width: grid.w; height: 88; hot: mouse.containsMouse
                        Accessible.role: Accessible.Button; Accessible.name: (value ? value.text + " " : "") + modelData.name
                        Row {
                            x: 16; y: 16; spacing: 6
                            Say { id: num; width: Math.min(implicitWidth, cell.width - 38 - sym.implicitWidth); text: cell.value ? cell.value.text : "–"; title: true; size: 22 }
                            Say { id: sym; anchors.baseline: num.baseline; quiet: true; size: 14; text: cell.modelData.symbol }
                        }
                        Say { x: 16; y: 52; width: parent.width - 32; quiet: true; size: 13; text: cell.modelData.name }
                        MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: if (cell.value) page.app.copy(cell.value.text) }
                        Tip { shown: mouse.containsMouse; text: qsTr("Copy") }
                    }
                }
            }
        }
    }
    ScrollBar { target: flick; visible: flick.visible && flick.contentHeight > flick.height + 1; x: parent.width - width - Math.max(0, (Theme.rim - width) / 2); y: Theme.under; height: Math.max(0, parent.height - y - Theme.rim) }
}
