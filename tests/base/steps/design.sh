# NEEDS: SIZE=960x600
# A theme drawn for one screen width: its bar and dock keep their proportions on another.
mkdir -p "$HOME/drawn"
for v in Bar:ff0000 Dock:0000ff; do printf 'import QtQuick\nRectangle { required property var nakar; color: "#%s" }\n' "${v#*:}" >"$HOME/drawn/${v%:*}.qml"; done
theme() { printf '{"api":1,"name":"%s"%s,"layout":{"bar":{"edge":"top","size":50},"dock":{"edge":"right","size":60}},"views":{"bar":"Bar.qml","dock":"Dock.qml"},"widgets":[]}' "$1" "$2" >"$HOME/drawn/theme.json"; ipc theme set "$HOME/drawn" >/dev/null; check "$1" "\"name\":\"$1\",\"error\":\"\"" ipc theme status; sleep .6; }
# how thick each one is, in pixels
thick() { photo "$1"; python3 -c 'import sys; from PIL import Image
i = Image.open(sys.argv[1]).convert("RGB"); w, h = i.size
near = lambda p, c: all(abs(a - b) < 9 for a, b in zip(p, c))
print(sum(near(i.getpixel((200, y)), (255, 0, 0)) for y in range(h)), sum(near(i.getpixel((x, h // 2)), (0, 0, 255)) for x in range(w)))' "$OUT/$1.png"; }
theme Fixed ''; check "without a width, sizes are what they are" '^50 60$' thick fixed
theme Drawn ',"design":1920'; check "drawn for 1920, on a screen half as wide they are half" '^25 30$' thick drawn
theme Same ',"design":960'; check "on its own width, the size it was drawn" '^50 60$' thick same
printf '{"api":1,"name":"Bad","design":12}' >"$HOME/drawn/theme.json"; check "a width that makes no sense is refused" '"error":"[^"]' ipc theme status
