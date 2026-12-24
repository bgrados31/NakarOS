import QtQuick

// Short in-app notification. `show(text)`; with `bad`, in the error color. `hold` keeps it up until `release`.
Rectangle {
    id: toast
    property string text: ""
    property bool bad: false
    // one that stays until the job finishes
    property bool held: false
    function hold(t) { text = t; bad = false; held = true; timer.stop(); }
    function release() { if (held) { held = false; text = ""; } }
    function show(t, isBad) { held = false; text = t; bad = !!isBad; timer.interval = Math.max(2200, t.length * 60); timer.restart(); }
    visible: text !== ""
    z: 900
    width: Math.min(label.implicitWidth + 40, parent ? parent.width - 16 : 9999); height: label.implicitHeight + (Theme.angular ? 18 : 24)
    radius: Theme.angular ? 0 : Math.min(22, height / 2)
    color: Theme.angular ? Theme.navA(0.92) : bad ? Theme.mix(Theme.panel, Theme.danger, 0.12) : Theme.panel
    border.width: 1; border.color: Theme.creamA(Theme.angular ? 0.25 : 0.12)
    Timer { id: timer; onTriggered: toast.text = "" }
    Rectangle { visible: Theme.angular; width: 4; height: parent.height; anchors.verticalCenter: parent.verticalCenter; color: toast.bad ? Theme.danger : Theme.teal }
    Text {
        id: label
        anchors.centerIn: parent; width: Math.min(implicitWidth, toast.width - 24)
        wrapMode: Text.Wrap; maximumLineCount: 2; elide: Text.ElideRight; horizontalAlignment: Text.AlignHCenter
        text: Theme.phrase(toast.text); color: Theme.cream; font.family: Theme.ui; font.pixelSize: Theme.angular ? 12 : 14; font.weight: Theme.angular ? Font.Bold : 580; font.letterSpacing: Theme.angular ? 1.5 : 0
    }
}
