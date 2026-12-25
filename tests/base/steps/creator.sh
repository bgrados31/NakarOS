# The creator: a custom theme built from the built-in one, edited while in use and taken to another computer.
themes() { nakar desktop themes "$@"; }
check "creates one from the built-in one" '"id":"my-theme".*"own":true' themes create tide "My theme"
T=$HOME/.local/share/nakar/themes/my-theme
themes apply $T >/dev/null
check "the desktop uses it" '"name":"My theme"' ipc theme status
R=$(ipc theme status | jq .revision)
echo '{"accent":"#7a4dff","windows":{"radius":8,"border":{"width":2,"color":"accent"}}}' | themes edit my-theme >/dev/null
check "changing the color shows right away" '"accent":"#7a4dff"' ipc theme status
[ "$(ipc theme status | jq .revision)" = "$R" ] && ok "without reloading the components" || ko "without reloading the components" "$R"
sleep .6; photo creator-purple
nakar desktop themes read my-theme | jq '{all}' >$HOME/before; echo '{"accent":"#00aa66"}' | themes edit my-theme >/dev/null; check "changes" '#00aa66' ipc theme status
themes edit my-theme <$HOME/before >/dev/null; check "and can be undone" '"accent":"#7a4dff"' ipc theme status
echo "{\"wallpaper\":\"$NAKAR_DATA/themes/tide/wallpapers/silk.jpg\"}" | themes edit my-theme >/dev/null
check "saves the wallpaper inside the theme" 'own/background-1.jpg' cat $T/theme.json
check "and adds it" 'own/background-1.jpg' ipc wallpaper status
no "an invalid color breaks nothing" '"red"' sh -c "echo '{\"colors\":{\"accent\":\"rojo\"}}' | nakar desktop themes edit my-theme 2>&1; cat $T/theme.json"
check "built-in ones are untouched" 'Los temas de fábrica no se cambian' sh -c "echo '{\"radius\":3}' | nakar desktop themes edit tide 2>&1"
check "the active one cannot be deleted" 'Pon otro antes' sh -c "nakar desktop themes delete my-theme 2>&1"
check "exports" '"ok":true' themes export my-theme $HOME/mine.nakartheme
check "and imports under another name" '"id":"my-theme-2"' themes import $HOME/mine.nakartheme
mkdir -p $T/tools; echo x >$T/tools/make.sh; jq '.pack={"needs":"99.0.0","without":["tools"]}' $T/theme.json >$HOME/t && cat $HOME/t >$T/theme.json; themes export my-theme $HOME/later.nakartheme >/dev/null
no "its workshop stays at home" 'tools' bsdtar -tf $HOME/later.nakartheme
check "and one for a later version says so" 'necesita una versión más nueva' sh -c "NAKAR_VERSIONS_DIR=$HOME/v; mkdir -p $HOME/v; echo 0.1.3 >$HOME/v/version; export NAKAR_VERSIONS_DIR; nakar desktop themes import $HOME/later.nakartheme 2>&1"
no "without symlinks inside" . find $HOME/.local/share/nakar/themes/my-theme-2 -type l
themes apply $NAKAR_DATA/themes/tide >/dev/null
check "once left, it can be deleted" '"ok":true' themes delete my-theme
