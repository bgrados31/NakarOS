# Gallery of themes and visible wallpapers (ThemeGallery reusable) and automatic rotation.
OUT_LIST=$(nakar desktop themes list)
echo "$OUT_LIST" | grep -q '"name":"Marea"' && ok "lists themes with real metadata" || ko "lists themes with real metadata" "$OUT_LIST"

# Built-in theme saved by id (not by path) and clean fallback if an old path disappears
nakar desktop themes apply "$NAKAR_DATA/themes/tide" >/dev/null
SAVED=$(cat "$XDG_STATE_HOME/nakar/theme")
[ "$SAVED" = "tide" ] && ok "built-in theme saved by id" || ko "built-in theme saved by id" "$SAVED"
sleep .4
check "the desktop loads the theme by id" '"name":"Tide"' ipc theme status

printf '%s' "/nix/store/00000000000000000000000000000000-old/share/nakar/themes/tide" >"$XDG_STATE_HOME/nakar/theme"
OUT_STALE=$(nakar desktop themes list)
echo "$OUT_STALE" | grep -q 'themes/tide' && ok "listing falls back to built-in on old path" || ko "listing falls back to built-in on old path" "$OUT_STALE"
sleep .6
check "the desktop falls back to built-in on old path" '"name":"Tide"' ipc theme status

OUT_ROT=$(nakar desktop themes rotation --on --minutes 15)
echo "$OUT_ROT" | grep -q '"rotateEnabled":true' && ok "enables wallpaper rotation in appearance.json" || ko "enables wallpaper rotation in appearance.json" "$OUT_ROT"
check "the desktop receives rotation live" '"rotateEnabled":true' ipc prefs status

ipc panel open background
check "opens the wallpapers and themes panel" '"panel":"background"'
sleep .8; photo panel-themes-wallpapers
