import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Full-screen screenshot viewer (shared by both faces): ←/→ arrows, Esc, or click outside to close.
Item {
    id: box
    required property var app
    anchors.fill: parent
    visible: app.lightboxShown
    z: 860

    readonly property var shots: app.lightboxShots || []
    readonly property var cur: shots.length ? shots[Math.min(app.lightboxIndex, shots.length - 1)] : null

    Rectangle { anchors.fill: parent; color: Qt.rgba(0, 0, 0, 0.86) }
    MouseArea { anchors.fill: parent; onClicked: box.app.closeLightbox(); onWheel: w => w.accepted = true }

    // Captura centrada
    Item {
        id: stage
        anchors.centerIn: parent
        width: Math.min(parent.width - 104, 1280)
        height: Math.min(parent.height - 130, 760)
        MouseArea { anchors.fill: parent }
        AppArt {
            anchors.fill: parent
            app: box.app
            sourceUrl: box.cur ? (box.cur.full || box.cur.thumb || "") : ""
            decodeWidth: 1600
            fillMode: Image.PreserveAspectFit
            fallbackIcon: "image"
            tint: Theme.cream
            radius: Theme.angular ? 0 : 18
        }
    }

    // Top header with counter and close button
    Row {
        anchors.top: parent.top; anchors.topMargin: 16; anchors.right: parent.right; anchors.rightMargin: 20
        spacing: 12
        Text {
            visible: box.shots.length > 1
            anchors.verticalCenter: parent.verticalCenter
            text: (box.app.lightboxIndex + 1) + " / " + box.shots.length
            color: "#ece8e1"; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold
        }
        RoundButton { icon: "close"; tip: qsTr("Close  ·  Esc"); ink: "#ece8e1"; soft: true; onClicked: box.app.closeLightbox() }
    }

    // Flechas anterior / siguiente
    RoundButton {
        visible: box.shots.length > 1
        anchors.left: parent.left; anchors.leftMargin: 16; anchors.verticalCenter: parent.verticalCenter
        size: 44; icon: "back"; tip: qsTr("Previous"); ink: "#ece8e1"; soft: true
        onClicked: box.app.stepLightbox(-1)
    }
    RoundButton {
        visible: box.shots.length > 1
        anchors.right: parent.right; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter
        size: 44; icon: "forward"; tip: qsTr("Next"); ink: "#ece8e1"; soft: true
        onClicked: box.app.stepLightbox(1)
    }

    // Caption if present
    Text {
        visible: !!box.cur && !!box.cur.caption
        anchors.bottom: parent.bottom; anchors.bottomMargin: 18; anchors.horizontalCenter: parent.horizontalCenter
        width: Math.min(implicitWidth, parent.width - 64)
        horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; maximumLineCount: 2; elide: Text.ElideRight
        text: box.cur ? (box.cur.caption || "") : ""
        color: "#ece8e1"; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.Medium
    }
}
