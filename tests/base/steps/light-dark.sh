# Switching between light and dark never stops the picture. KDE's color tool asks KWin to freeze the screen (its "blendchanges" effect).
effects() { busctl --user get-property org.kde.KWin /Effects org.kde.kwin.Effects "$1" 2>&1; }
sleep 2; n=0; ipc orders run mode
for i in $(seq 80); do effects activeEffects | grep -q blendchanges && n=$((n + 1)); sleep .01; done
echo "frozen in $n of 80 looks" >"$OUT/frozen"; check "it changes" '"dark":true' ipc mode status
[ "$n" = 0 ] && ok "and the screen does not freeze" || ko "and the screen does not freeze" "$n of 80 looks"
