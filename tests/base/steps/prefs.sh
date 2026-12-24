# Live preferences from Settings (`base/Prefs.qml`): no polling, atomic write, defaults if missing or broken.
mkdir -p "$HOME/Escritorio"
touch "$HOME/Escritorio/Notas.txt"

# 1. Initial default state and Tide theme capabilities
check "Tide declares supports in theme.json" '"bar.visible"' ipc prefs status
check "default values without configuration" '"showRunning":true' ipc prefs status

# 2. Live desktop (atomic write like Settings)
kwrite >/dev/null 2>&1 &
check "opens KWrite in the dock" 'kwrite' ipc apps dock

cat >"$XDG_CONFIG_HOME/nakar/desktop.json.tmp" <<'JSON'
{
  "bar": { "visible": false, "edge": "top", "size": 50, "autoHide": false, "zones": { "left": "window", "center": "today", "right": "capture" } },
  "dock": { "visible": true, "edge": "bottom", "size": 78, "autoHide": false, "showRunning": false, "magnify": true },
  "desktop": { "clickAction": "launcher", "showIcons": true, "wheelSwitchDesktop": true }
}
JSON
mv "$XDG_CONFIG_HOME/nakar/desktop.json.tmp" "$XDG_CONFIG_HOME/nakar/desktop.json"

check "hides the bar live" '"visible":false' ipc prefs status
no "hides unpinned windows from the dock when showRunning is false" 'kwrite' ipc apps dock
sleep .5; photo prefs-desktop

# 3. Appearance, animations, level and wallpaper rotation live
cat >"$XDG_CONFIG_HOME/nakar/appearance.json.tmp" <<'JSON'
{ "fontSize": 13, "fontScale": 1.3, "transparency": false, "rotateEnabled": true, "rotateMinutes": 15, "rotateDir": "" }
JSON
mv "$XDG_CONFIG_HOME/nakar/appearance.json.tmp" "$XDG_CONFIG_HOME/nakar/appearance.json"
printf 'light' >"$XDG_STATE_HOME/nakar/level.tmp"
mv "$XDG_STATE_HOME/nakar/level.tmp" "$XDG_STATE_HOME/nakar/level"
printf '[KDE]\nAnimationDurationFactor=0.00\n' >"$XDG_CONFIG_HOME/kdeglobals.tmp"
mv "$XDG_CONFIG_HOME/kdeglobals.tmp" "$XDG_CONFIG_HOME/kdeglobals"

check "applies font size and transparency live" '"fontScale":1.3' ipc prefs status
check "disables animations from kdeglobals" '"animations":false' ipc prefs status
check "reads graphic level live" '"level":"light"' ipc prefs status

WP_BEFORE=$(ipc wallpaper status | jq -r '.chosen')
ipc prefs rotateNext; sleep .4
WP_AFTER=$(ipc wallpaper status | jq -r '.chosen')
test "$WP_BEFORE" != "$WP_AFTER" && ok "wallpaper rotation changes the wallpaper" || ko "wallpaper rotation changes the wallpaper" "$WP_BEFORE -> $WP_AFTER"

# 4. Notifications: Do Not Disturb, position, duration and per-app rules
cat >"$XDG_CONFIG_HOME/nakar/notifications.json.tmp" <<'JSON'
{
  "dnd": true, "scheduleEnabled": false, "scheduleFrom": "22:00", "scheduleTo": "08:00",
  "dndFullscreen": true, "position": "bottomRight", "timeoutSec": 3, "sounds": false,
  "appRules": { "Bloqueada": { "enabled": false, "sound": false, "onLock": false } }
}
JSON
mv "$XDG_CONFIG_HOME/nakar/notifications.json.tmp" "$XDG_CONFIG_HOME/nakar/notifications.json"

check "enables Do Not Disturb live" '"quiet":true' ipc prefs status
check "changes notification position" '"noticePosition":"bottomRight"' ipc prefs status
check "changes notification duration" '"noticeTimeoutMs":3000' ipc prefs status

# Restore visible bar and turn off Do Not Disturb to test per-app rule and position
cat >"$XDG_CONFIG_HOME/nakar/desktop.json.tmp" <<'JSON'
{ "bar": { "visible": true, "edge": "top", "size": 50, "autoHide": false, "zones": { "left": "window", "center": "today", "right": "control" } }, "dock": { "visible": true, "edge": "bottom", "size": 78, "autoHide": false, "showRunning": true, "magnify": false }, "desktop": { "clickAction": "menu", "showIcons": false, "wheelSwitchDesktop": true } }
JSON
mv "$XDG_CONFIG_HOME/nakar/desktop.json.tmp" "$XDG_CONFIG_HOME/nakar/desktop.json"
cat >"$XDG_CONFIG_HOME/nakar/notifications.json.tmp" <<'JSON'
{ "dnd": false, "position": "bottomRight", "timeoutSec": 5, "sounds": false, "appRules": { "Bloqueada": { "enabled": false, "sound": false, "onLock": false } } }
JSON
mv "$XDG_CONFIG_HOME/nakar/notifications.json.tmp" "$XDG_CONFIG_HOME/nakar/notifications.json"
check "turns off Do Not Disturb live" '"quiet":false' ipc prefs status

notifies Bloqueada dialog-information "No debe salir" "Silenciada por regla"
sleep .4
check "per-app rule blocks silenced notifications" '"count":0' ipc notices status

notifies Permitida dialog-information "Aviso permitido" "Debe aparecer abajo a la derecha"
check "deja pasar avisos permitidos" '"count":1' ipc notices status
sleep .4; photo prefs-notice-down

# 5. Tolerance to broken JSON (falls back to defaults without failing)
printf '{broken' >"$XDG_CONFIG_HOME/nakar/desktop.json.tmp"
mv "$XDG_CONFIG_HOME/nakar/desktop.json.tmp" "$XDG_CONFIG_HOME/nakar/desktop.json"
check "broken JSON falls back to defaults" '"showRunning":true' ipc prefs status
