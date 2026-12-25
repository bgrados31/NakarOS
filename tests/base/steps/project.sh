# NEEDS: SCREENS=2 SIZE=1000x700 LIMIT=75
# Sharing the picture with another screen (Super+P), with two screens of the test KWin.
now() { ipc panel projected; }
screens() { kscreen-doctor -j | sed 's/\x1b\[[0-9;]*m//g' | jq -r '[.outputs[] | "\(.enabled) \(.replicationSource != 0) \(.pos.x)"] | sort | join(", ")'; }
key 125+25; check "Meta+P opens it" '"panel":"project"'; check "and knows how they are" '"mode":"extend","index":2,"others":1' now; sleep .8; photo project
key 125+25; check "again: the next one" '"index":3' now; key 105 105; check "the arrows too" '"index":1' now
key 28; check "Enter duplicates" '"mode":"mirror"' now; check "one repeats the other" 'true true' screens; check "and it closes" '"panel":""'
ipc panel project; check "it stays" '"mode":"mirror","index":1' now; sleep .3; key 2; check "1, only the computer" '"mode":"pc"' now; check "the other one is off" 'false false' screens; check "closed" '"panel":""'; sleep .5; photo alone
ipc panel project; check "it can come back" '"mode":"pc"' now; sleep .3; key 4; check "3, one beside the other" '"mode":"extend"' now; check "both on, and not one over the other" 'true false 0, true false 1000' screens
ipc panel project; check "and only the other one" '"mode":"extend"' now; sleep .3; key 5; check "4" '"mode":"second"' now; check "the main one is off" 'false false' screens; sleep .8
ipc panel project; check "and it is not lost" '"mode":"second"' now; sleep .3; key 4; check "back to both" '"mode":"extend"' now; ipc notices status | grep -q '"count":0' && ok "nothing to announce: it was chosen here" || ko "announced" "$(ipc notices status)"
sleep 4.5; kscreen-doctor output.Virtual-1.disable >/dev/null 2>&1; sleep 1; kscreen-doctor output.Virtual-1.enable >/dev/null 2>&1; check "one that is connected is announced" '"count":1' ipc notices status; sleep .6; photo announced
# A theme that draws its own panels and never heard of this one: the base draws it, and its views are not told
cp -r "$NAKAR_DATA/themes/tide" "$HOME/older"; jq '.panels = ["letter", "nook"] | .name = "Older"' "$NAKAR_DATA/themes/tide/theme.json" >"$HOME/older/theme.json"; ipc theme set "$HOME/older" >/dev/null; check "an older theme" '"name":"Older"' ipc theme status
key 125+25; check "Super+P works in it too" '"mode":"extend"' now; sleep .6; photo older; key 1; check "and Escape closes it" '"panel":""'
