import QtQuick
import Nakar.Parts

// Quick look header: name, details, and buttons, colored by its kind.
QuickLook {
    id: ql
    headroom: small ? 52 : 64
    Item {
        id: head
        width: parent.width; height: ql.small ? 52 : 64
        Rectangle { anchors.fill: parent; color: Theme.nav }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 2; color: ql.tint; opacity: 0.85 }
        MouseArea { anchors.fill: parent }
        VIcon { id: sign; x: ql.small ? 14 : 24; anchors.verticalCenter: parent.verticalCenter; name: ql.entry ? ql.entry.icon : "file"; size: 20; color: ql.tint }
        Column {
            anchors.left: sign.right; anchors.leftMargin: 14; anchors.right: buttons.left; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
            Title { width: parent.width; elide: Text.ElideMiddle; text: ql.entry ? ql.entry.name : ""; size: ql.small ? 24 : 30; color: Theme.cream }
            Text {
                visible: ql.height > 260
                width: parent.width; elide: Text.ElideRight
                text: ql.detail
                color: Theme.muted; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 12
            }
        }
        Row {
            id: buttons
            anchors.right: parent.right; anchors.rightMargin: ql.small ? 6 : 12; anchors.verticalCenter: parent.verticalCenter; spacing: 6
            BarButton { visible: ql.width >= 700; anchors.verticalCenter: parent.verticalCenter; icon: "back"; tip: "Anterior  ·  ←"; enabled: ql.canBack; onActivated: ql.step(-1) }
            BarButton { visible: ql.width >= 700; anchors.verticalCenter: parent.verticalCenter; icon: "forward"; tip: "Siguiente  ·  →"; enabled: ql.canNext; onActivated: ql.step(1) }
            TextButton { visible: ql.width >= 420; text: "ABRIR"; filled: true; onClicked: ql.open() }
            BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "close"; tip: "Cerrar  ·  Espacio"; onActivated: ql.close() }
        }
    }
}
