# Wallpapers and lock screens of one's own: made, used by day and by night, and taken to a file and back.
gallery() { nakar desktop gallery "$@"; }
W=$NAKAR_DATA/themes/tide/wallpapers; K=$HOME/.local/share/nakar
check "makes a wallpaper with its night" '"id":"calm"' sh -c "echo '{\"name\":\"Calm\",\"day\":\"$W/silk.jpg\",\"night\":\"$W/abyss.jpg\"}' | nakar desktop gallery create wallpaper"
nakar background set:calm; check "the desktop wears it" 'wallpapers/calm/day.jpg' ipc wallpaper status
ipc mode set dark; check "and at night, the other" 'wallpapers/calm/night.jpg' ipc wallpaper status; ipc mode set light
check "it can't be deleted while in use" '[a-z]' sh -c "nakar desktop gallery delete wallpaper calm 2>&1 >/dev/null"; [ -d $K/wallpapers/calm ] && ok "and it is still there" || ko "and it is still there" "$(ls $K/wallpapers)"
no "one that climbs out of its folder is not used" 'etc' sh -c "nakar background set:../../../etc 2>&1; sleep .3; cat $HOME/.config/nakar/*.json | grep 'set:\.\.'"
check "lists the lock screens that come with it" 'nakar:poster' gallery local
gallery lock nakar:poster >/dev/null; check "and uses one" '"stack": *true' cat $HOME/.config/nakar/lock.json
check "makes one of its own" '"id":"mine"' sh -c "echo '{\"name\":\"Mine\",\"clock\":{\"place\":\"corner\"},\"day\":\"$W/silk.jpg\"}' | nakar desktop gallery create lock"
check "an invented style is turned down" '[A-Z]' sh -c "echo '{\"name\":\"Odd\",\"clock\":{\"place\":\"x\"}}' | nakar desktop gallery create lock 2>&1 >/dev/null"; [ ! -e $K/locks/odd ] && ok "and leaves nothing" || ko "and leaves nothing" "$(ls $K/locks)"
gallery export lock mine $HOME/mine.zip >/dev/null; check "comes back from a .zip" '"id":"mine-2"' gallery import $HOME/mine.zip
nakar background theme; check "once left, it goes to the trash" '"ok":true' gallery delete wallpaper calm
