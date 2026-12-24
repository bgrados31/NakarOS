#!/usr/bin/env bash
# Prepares safe mock data (audio, brightness and fake kscreen-doctor) to test Settings without touching the real system.
set -euo pipefail
d=$1
mkdir -p "$d/bin" "$d/backlight/intel_backlight"

cat >"$d/sound.json" <<'JSON'
{
  "outputs": [
    {"id": "1", "name": "speakers", "description": "Altavoces integrados", "volume": 0.72, "muted": false, "default": true},
    {"id": "2", "name": "headphones", "description": "Auriculares USB-C", "volume": 0.55, "muted": false, "default": false}
  ],
  "inputs": [
    {"id": "10", "name": "mic", "description": "Micrófono interno", "volume": 0.80, "muted": false, "default": true}
  ],
  "streams": [
    {"id": "20", "app": "Firefox", "name": "Música", "volume": 0.65, "muted": false}
  ]
}
JSON

echo 1000 >"$d/backlight/intel_backlight/max_brightness"
echo 750 >"$d/backlight/intel_backlight/brightness"

cat >"$d/bin/kscreen-doctor" <<'SH'
#!/usr/bin/env bash
if [[ "${1:-}" = "-j" ]]; then
cat <<'JSON'
{
  "outputs": [
    {
      "id": 1, "name": "eDP-1", "connected": true, "enabled": true, "primary": true,
      "pos": {"x": 0, "y": 0}, "scale": 1.0, "rotation": 1, "currentModeId": "1",
      "modes": [
        {"id": "1", "size": {"width": 1920, "height": 1080}, "refreshRate": 60.0},
        {"id": "2", "size": {"width": 1600, "height": 900}, "refreshRate": 60.0}
      ],
      "preferredModes": ["1"]
    },
    {
      "id": 2, "name": "HDMI-A-1", "connected": true, "enabled": true, "primary": false,
      "pos": {"x": 1920, "y": 0}, "scale": 1.0, "rotation": 1, "currentModeId": "10",
      "modes": [
        {"id": "10", "size": {"width": 2560, "height": 1440}, "refreshRate": 144.0},
        {"id": "11", "size": {"width": 1920, "height": 1080}, "refreshRate": 60.0}
      ],
      "preferredModes": ["10"]
    }
  ]
}
JSON
exit 0
fi
exit 0
SH
chmod +x "$d/bin/kscreen-doctor"
