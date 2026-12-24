# Mock environment for Settings (never touches real computer audio, displays or network)
export NAKAR_SOUND_MOCK="$F/sound.json"
export NAKAR_BACKLIGHT_DIR="$F/backlight"
export PATH="$F/bin:$PATH"
export PULSE_SERVER="unix:/nonexistent"
export PIPEWIRE_REMOTE="unix:/nonexistent"
# The built-in widgets and, besides the active theme, another one that brings its own
mkdir -p "$NAKAR_DATA/base" "$XDG_DATA_HOME/nakar/themes"
[ -e "$NAKAR_DATA/base/widgets" ] || ln -s "$REPO/base/widgets" "$NAKAR_DATA/base/widgets"
cp -r --no-preserve=mode "$REPO/base/template" "$XDG_DATA_HOME/nakar/themes/night"
sed -i 's/"name": *"[^"]*"/"name": "Noche"/' "$XDG_DATA_HOME/nakar/themes/night/theme.json"
export NAKAR_THEMES_EXTRA="$(cat "$HOME/.local/state/nakar/theme" 2>/dev/null || true)"

ir() { probe go "$1" >/dev/null; sleep "${2:-.35}"; }
act() { probe act "$1" >/dev/null; sleep "${2:-.25}"; }
search() { probe search "$1" >/dev/null; sleep "${2:-.25}"; }
mode() { probe mode "$1" >/dev/null; sleep "${2:-.25}"; }
measure() {
    local r; r=$(probe measure)
    if echo "$r" | grep -q '"ok":true'; then ok "alignment $1 ($r)"; else ko "alignment $1" "$r"; fi
}
