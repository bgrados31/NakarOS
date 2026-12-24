# NEEDS: LIMIT=100
# A file is dropped on Nako and it does something with it. Also organizes Downloads, asking permission and being able to undo.
est() { ipc mascot status; }
mkdir -p "$HOME/Fotos" "$HOME/Descargas"; cp "$REPO/themes/tide/wallpapers/lagoon.jpg" "$HOME/Fotos/Cabo del Norte.jpg"
sleep 6.5; ipc mascot quiet; sleep .5
ipc mascot drop "$HOME/Fotos/Cabo del Norte.jpg"; check "looks at what it is given and says what it can do" '"buttons":\["shrink"' est; sleep 1.6; photo given
ipc mascot press shrink; sleep .6; photo making; sleep 4; check "shrinks it" 'De [0-9,.]* .B a' est; sleep .8; photo done
si() { [ -n "$(ls "$HOME/Fotos" | grep "$1")" ] && ok "$2" || ko "$2" "$(ls "$HOME/Fotos")"; }
si "^Cabo del Norte.jpg$" "the original is still there"; si "^Cabo del Norte .*jpg$" "and the smaller one is next to it"
ipc mascot press no; sleep 1.5
# for real: dragged from a window to the bar
printf 'import QtQuick\nimport Quickshell\nShellRoot { FloatingWindow { implicitWidth: 300; implicitHeight: 200; Rectangle { anchors.fill: parent; color: "#88ccee"; Item { anchors.fill: parent; Drag.active: ma.drag.active; Drag.dragType: Drag.Automatic; Drag.supportedActions: Qt.CopyAction; Drag.mimeData: ({"text/uri-list": "file://%s/Fotos/Cabo%%20del%%20Norte.jpg\\r\\n"}); MouseArea { id: ma; anchors.fill: parent; drag.target: Item {} } } } } }' "$HOME" >"$HOME/loose.qml"
quickshell -p "$HOME/loose.qml" >"$OUT/loose.log" 2>&1 & sleep 2; photo window
drag 700 430 700 26; check "dropping it on its island also works" '"buttons":\["shrink"' est; sleep 1; photo dropped
ipc mascot quiet; sleep .5
for f in a.pdf b.pdf c.jpg d.png e.zip f.mp3; do echo x >"$HOME/Descargas/$f"; done; touch -d '2 hours ago' "$HOME"/Descargas/*
ipc mascot ask "ordena mis descargas"; check "explains what it would do and waits" 'Irían así' est; sleep .6; photo downloads; [ -f "$HOME/Descargas/a.pdf" ] && ok "without permission moves nothing" || ko "without permission moves nothing" "$(ls "$HOME/Descargas")"
ipc mascot press "$(est | jq -r .buttons[0])"; check "with permission, to its folder" 'archivos en su carpeta' est; no "nothing left loose" 'pdf' sh -c "ls -p '$HOME/Descargas' | grep -v /"; sleep .5; photo ordenadas
ipc mascot press back; check "and can be undone" 'a.pdf' ls "$HOME/Descargas"
