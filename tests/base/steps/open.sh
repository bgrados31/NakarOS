# Opening apps: a click on a pinned one starts it, and a theme can ask for the usual one for each thing.
printf '[Desktop Entry]\nType=Application\nName=Probe\nExec=touch %s/started\n' "$HOME" >"$HOME/.local/share/applications/probe.desktop"
printf '[Desktop Entry]\nType=Application\nName=Net\nCategories=WebBrowser;\nMimeType=x-scheme-handler/http;\nExec=touch %s/browsed\n' "$HOME" >"$HOME/.local/share/applications/net.desktop"
printf '[Default Applications]\nx-scheme-handler/http=net.desktop\n' >"$HOME/.config/mimeapps.list"
echo '["probe"]' >"$HOME/.config/nakar/pinned.json"; check "a pinned app is on the bar" '"id":"probe"' ipc apps dock; sleep .8
click 700 818; check "a click starts it" started ls "$HOME"
# The person's own way of opening an app wins over the system's, also after the list is read again
printf '[Desktop Entry]\nType=Application\nName=Mine\nExec=touch %s/mine\n' "$HOME" >"$HOME/.local/share/applications/org.kde.konsole.desktop"
echo '["org.kde.konsole"]' >"$HOME/.config/nakar/pinned.json"; sleep 1
for i in 1 2 3; do touch "$HOME/.local/share/applications/again$i.desktop"; sleep .6; done
check "an app changed by the person keeps their name" '"id":"org.kde.konsole","name":"Mine"' ipc apps dock
click 700 818; check "and opens their way" mine ls "$HOME"

mkdir -p "$HOME/asks"
cat >"$HOME/asks/Bar.qml" <<'Q'
import QtQuick
Rectangle { required property var nakar; MouseArea { anchors.fill: parent; onClicked: nakar.apps.usual("browser", a => a && nakar.apps.launch(a)) } }
Q
echo '{"api":1,"name":"Asks","layout":{"bar":{"edge":"top","size":40}},"views":{"bar":"Bar.qml"}}' >"$HOME/asks/theme.json"
ipc theme set "$HOME/asks" >/dev/null; check "a theme with a browser button loads" '"name":"Asks","error":"","fallen":\[\]' ipc theme status; sleep 1
click 300 20; check "and opens the person's browser" browsed ls "$HOME"

# An app with two entries for the same program, one of them hidden: only one place on the bar
for f in twin org.twin.Twin; do printf '[Desktop Entry]\nType=Application\nName=Twin\nExec=true\nStartupWMClass=twin\n' >"$HOME/.local/share/applications/$f.desktop"; done
echo NoDisplay=true >>"$HOME/.local/share/applications/org.twin.Twin.desktop"; echo '["twin"]' >"$HOME/.config/nakar/pinned.json"; sleep .8
printf '//@ pragma AppId org.twin.Twin\nimport Quickshell\nFloatingWindow { title: "Twin" }\n' >"$HOME/twin.qml"; quickshell -p "$HOME/twin.qml" >/dev/null 2>&1 &
check "a window of the hidden entry goes with the visible one" '"id":"twin","name":"Twin","pinned":true,"windows":1' ipc apps dock
no "and not apart" 'org.twin.Twin' ipc apps dock

# An app that takes its time: the bar says that it is opening, until there is a window
pkill -f "$HOME/twin.qml"; no "its window closes" '"windows":1' ipc apps dock
printf '#!/bin/sh\nsleep 3; for v in $(env | sed -n "s/^\\(__QUICKSHELL[^=]*\\)=.*/\\1/p"); do unset $v; done; exec quickshell -p %s/twin.qml\n' "$HOME" >"$HOME/slow"; chmod +x "$HOME/slow"
sed -i "s|^Exec=.*|Exec=$HOME/slow|" "$HOME/.local/share/applications/twin.desktop"; ipc theme set tide >/dev/null; sleep 9
no "what never had a window is forgotten" '"opening":true' ipc apps dock
click 700 818; check "it says that it is opening" '"id":"twin","name":"Twin","pinned":true,"windows":0,"active":false,"opening":true' ipc apps dock; photo opening
check "and no longer when its window comes" '"id":"twin","name":"Twin","pinned":true,"windows":1,"active":[a-z]*,"opening":false' ipc apps dock
