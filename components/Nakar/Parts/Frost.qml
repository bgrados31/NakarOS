import QtQuick
import QtQuick.Effects

// Glass panel: shows a blurred view of what lies underneath (`behind`, which cannot contain it).
Item {
    id: frost
    property Item behind: null
    property point at: Qt.point(x, y)          // where it sits, in `behind` coordinates
    property real veil: 0.72
    readonly property real corner: Theme.angular ? 0 : 18
    RectangularShadow { visible: !Theme.angular && !Theme.plain; anchors.fill: parent; radius: frost.corner; blur: 26; offset.y: 6; color: Qt.rgba(0, 0.1, 0.13, Theme.dark ? 0.5 : 0.2) }
    Rectangle { anchors.fill: parent; radius: frost.corner; color: Theme.panel }
    ShaderEffectSource {
        id: under
        anchors.fill: parent
        sourceItem: frost.visible ? frost.behind : null
        sourceRect: Qt.rect(frost.at.x, frost.at.y, frost.width, frost.height)
        visible: false
    }
    MultiEffect { visible: !!frost.behind && Theme.angular; anchors.fill: parent; source: under; blurEnabled: true; blur: 1; blurMax: 48; autoPaddingEnabled: false }
    Rectangle { anchors.fill: parent; radius: frost.corner; color: Theme.fade(Theme.panel, Theme.angular ? frost.veil : 1); border.width: 1; border.color: Theme.creamA(Theme.angular ? 0.16 : 0.09) }
}
