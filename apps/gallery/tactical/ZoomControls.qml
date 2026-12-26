import QtQuick
import Nakar.Parts

// ZOOM beside ACTIONS: - and + as linked diamonds (towards the centre, as the keys), then the
// percentage, which goes to 100 % and back to fitted, and FIT in the small caps of "BY NAME ▾".
// Hovering says what each does on ACTIONS' hint line. A narrow window drops FIT (`showFit`).
Row {
    id: zc
    required property var stage
    property bool showFit: true
    required property var look
    readonly property bool fitted: stage.fitted
    spacing: 0
    height: 35

    function hintIf(on, text) { look.hint = on ? text : (look.hint === text ? "" : look.hint); }

    Diamond {
        glyph: "−"
        enabled: zc.stage.k > zc.stage.minK + 0.001
        onHoveredChanged: zc.hintIf(hovered, qsTr("Zoom out  ·  −").toUpperCase())
        onClicked: zc.stage.zoomBy(0.8)
    }
    Rectangle { width: 10; height: 2; color: Theme.lineA(0.35); anchors.verticalCenter: parent.verticalCenter }
    Diamond {
        glyph: "+"
        enabled: zc.stage.k < zc.stage.maxK - 0.001
        onHoveredChanged: zc.hintIf(hovered, qsTr("Zoom in  ·  +").toUpperCase())
        onClicked: zc.stage.zoomBy(1.25)
    }
    Item { width: 14; height: 1 }
    Text {
        id: pct
        width: 52
        anchors.verticalCenter: parent.verticalCenter
        text: Math.round(zc.stage.k * 100) + " %"
        color: pctMouse.containsMouse ? Theme.white : Theme.cream
        font.family: Theme.ui; font.pixelSize: 15; font.weight: Font.Medium
        MouseArea {
            id: pctMouse
            anchors.fill: parent; anchors.margins: -6; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
            onContainsMouseChanged: zc.hintIf(containsMouse, zc.fitted ? qsTr("Actual size  ·  1").toUpperCase() : qsTr("Fit to window  ·  0").toUpperCase())
            onClicked: zc.fitted ? zc.stage.current() : zc.stage.fit()
        }
    }
    Text {
        visible: zc.showFit
        anchors.verticalCenter: parent.verticalCenter
        text: qsTr("Fit").toUpperCase()
        opacity: zc.fitted ? 0.35 : 1
        color: fitMouse.containsMouse && !zc.fitted ? Theme.white : Theme.creamA(0.6)
        font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 1
        MouseArea {
            id: fitMouse
            anchors.fill: parent; anchors.margins: -6; hoverEnabled: true
            cursorShape: zc.fitted ? Qt.ArrowCursor : Qt.PointingHandCursor
            onClicked: if (!zc.fitted) zc.stage.fit()
        }
    }
}
