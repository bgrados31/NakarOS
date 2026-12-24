# Opening apps: a click on a pinned one starts it, and a theme can ask for the usual one for each thing.
printf '[Desktop Entry]\nType=Application\nName=Probe\nExec=touch %s/started\n' "$HOME" >"$HOME/.local/share/applications/probe.desktop"
printf '[Desktop Entry]\nType=Application\nName=Net\nCategories=WebBrowser;\nMimeType=x-scheme-handler/http;\nExec=touch %s/browsed\n' "$HOME" >"$HOME/.local/share/applications/net.desktop"
printf '[Default Applications]\nx-scheme-handler/http=net.desktop\n' >"$HOME/.config/mimeapps.list"
echo '["probe"]' >"$HOME/.config/nakar/pinned.json"; check "a pinned app is on the bar" '"id":"probe"' ipc apps dock; sleep .8
click 700 818; check "a click starts it" started ls "$HOME"
mkdir -p "$HOME/asks"
cat >"$HOME/asks/Bar.qml" <<'Q'
import QtQuick
Rectangle { required property var nakar; MouseArea { anchors.fill: parent; onClicked: nakar.apps.usual("browser", a => a && nakar.apps.launch(a)) } }
Q
echo '{"api":1,"name":"Asks","layout":{"bar":{"edge":"top","size":40}},"views":{"bar":"Bar.qml"}}' >"$HOME/asks/theme.json"
ipc theme set "$HOME/asks" >/dev/null; check "a theme with a browser button loads" '"name":"Asks","error":"","fallen":\[\]' ipc theme status; sleep 1
click 300 20; check "and opens the person's browser" browsed ls "$HOME"
