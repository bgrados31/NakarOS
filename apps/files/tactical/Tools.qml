import QtQuick
import Nakar.Parts
import ".."
import "../Menus.js" as Menus

// Available actions here. With a selection, item actions (copy, cut, rename, trash); otherwise, folder actions
// (new, view, sort, hidden). Paste and undo appear when applicable. When tight, labels hide and then move to "...".
Row {
    id: tools
    required property var app
    property real room: 1000
    readonly property bool folded: room < 285
    readonly property bool chosen: app.sel.count > 0 && !folded
    readonly property bool plain: !folded && !chosen
    readonly property bool words: room >= 595
    readonly property bool trash: app.inTrash
    spacing: 2; height: 40
    function drop(from, list) { app.menu.openFrom(from, list, true); }
    function openSort() { drop(sort.visible ? sort : more, app.sortMenu()); }
    component Tool: BarButton { property string act: ""; anchors.verticalCenter: parent.verticalCenter; onActivated: if (act) tools.app.actions.act(act) }
    component Rule: Item { width: 11; height: 40; Rectangle { anchors.centerIn: parent; width: 1; height: 18; color: Theme.creamA(0.15) } }

    // selection count; click clears selection
    Item {
        visible: tools.chosen
        width: number.implicitWidth + 22; height: 40
        Rectangle {
            anchors.centerIn: parent; width: number.implicitWidth + 12; height: 20; radius: Math.min(Theme.radius, 10); color: Theme.angular ? Theme.cream : Theme.red
            Text { id: number; anchors.centerIn: parent; text: tools.app.sel.count; color: Theme.angular ? Theme.nav : Theme.redText; font.family: Theme.cond; font.weight: Font.Bold; font.pixelSize: 14 }
        }
        MouseArea { id: countMouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: tools.app.sel.clear() }
        Tip { shown: countMouse.containsMouse; text: Format.plural(tools.app.sel.count, "elegido", "elegidos") + "  ·  clic para soltar" }
    }
    Tool { visible: tools.chosen && !tools.trash; icon: "copy"; tip: "Copiar  ·  Ctrl+C"; act: "copy" }
    Tool { visible: tools.chosen && !tools.trash; icon: "cut"; tip: "Cortar  ·  Ctrl+X"; act: "cut" }
    Tool { visible: tools.chosen && !tools.trash; icon: "rename"; tip: "Cambiar el nombre  ·  F2"; act: "rename" }
    Tool { visible: tools.chosen && !tools.trash; icon: "trash"; danger: true; tip: "A la papelera  ·  Supr"; act: "trash" }
    Tool { visible: tools.chosen && tools.trash; icon: "restore"; label: "RESTAURAR"; act: "restore" }
    Tool { visible: tools.chosen && tools.trash; icon: "close"; danger: true; tip: "Borrar para siempre  ·  Supr"; act: "deltrash" }
    Rule { visible: tools.chosen }

    Tool { visible: tools.app.canPaste && !tools.folded; icon: "paste"; accent: true; act: "paste"
           tip: (tools.app.clip.mode === "cut" ? "Mover aquí " : "Pegar aquí ") + tools.app.clip.paths.length + "  ·  Ctrl+V" }
    Tool { visible: tools.app.undo.verb !== "" && !tools.folded; icon: "undo"; act: "undo"; tip: "Deshacer " + tools.app.undo.verb + "  ·  Ctrl+Z" }
    Rule { visible: tools.plain && (tools.app.canPaste || tools.app.undo.verb !== "") }

    Tool { visible: tools.plain && tools.trash && tools.app.listing.total > 0; icon: "trash"; label: "VACIAR"; danger: true; act: "empty" }
    BarButton {
        visible: tools.plain && tools.app.writable
        anchors.verticalCenter: parent.verticalCenter
        icon: "plus"; drop: true; label: tools.words ? "NUEVO" : ""; tip: tools.words ? "" : "Nuevo"
        onActivated: from => tools.drop(from, Menus.create(tools.app))
    }
    Choice {
        boxed: true
        visible: tools.plain
        anchors.verticalCenter: parent.verticalCenter
        options: [{ id: "cards", icon: "grid", tip: "Tarjetas  ·  Ctrl+Mayús+L" }, { id: "list", icon: "list", tip: "Lista  ·  Ctrl+Mayús+L" }]
        current: tools.app.listView ? "list" : "cards"
        onPicked: id => tools.app.actions.act("view:" + id)
    }
    BarButton {
        id: sort
        visible: tools.plain
        anchors.verticalCenter: parent.verticalCenter
        icon: "sort"; drop: true; label: tools.words ? "ORDENAR" : ""; tip: "Orden: " + Menus.sortLabel(tools.app.sort)
        onActivated: from => tools.drop(from, tools.app.sortMenu())
    }
    Tool { visible: tools.plain && !tools.app.inVirtual && !tools.trash; icon: "eye"; on: tools.app.showHidden; act: "hidden"; tip: (tools.app.showHidden ? "Esconder" : "Ver") + " los ocultos  ·  Ctrl+H" }
    Tool { visible: tools.plain && !tools.trash; icon: "refresh"; act: "refresh"; tip: "Actualizar  ·  F5" }
    BarButton {
        id: more
        anchors.verticalCenter: parent.verticalCenter
        icon: "more"; tip: "Más"
        onActivated: from => tools.drop(from, tools.folded ? Menus.all(tools.app) : tools.chosen ? tools.app.itemMenu() : Menus.more(tools.app))
    }
}
