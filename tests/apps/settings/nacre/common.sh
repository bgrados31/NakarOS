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

# Screenshots and automatic rule in one mode (light or dark), wide (1280x820), medium (900x640), narrow (300x560) and short (700x260)
at_all_sizes() {
    local m=$1 sz p
    mode "$m" .3
    for sz in 1280x820 900x640 300x560 700x260; do
        size "$sz"; sleep .3
        ir startup .3; rule "startup-$m-$sz"; photo "startup-$m-$sz"
        if [ "$sz" = "1280x820" ]; then
            for p in network bluetooth screens sound themes appearance desktop windows notifications input shortcuts apps power storage printers datetime account privacy accessibility system about; do
                ir "$p" .25; rule "$p-$m-$sz"; photo "$p-$m-$sz"
            done
        elif [ "$sz" = "900x640" ]; then
            for p in network screens sound windows input datetime privacy about; do
                ir "$p" .25; rule "$p-$m-$sz"; photo "$p-$m-$sz"
            done
        else
            for p in network screens themes appearance windows input datetime; do
                ir "$p" .25; rule "$p-$m-$sz"; photo "$p-$m-$sz"
            done
        fi
    done
    alive && ok "stays alive at all sizes"
}
