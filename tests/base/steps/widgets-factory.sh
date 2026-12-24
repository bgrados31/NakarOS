# NEEDS: LIMIT=120
# The seven built-in widgets: load, real mouse and keyboard interaction, options, and shots in light and dark at 1x and large (2x).
w() { ipc widgets status; }
which_one() { w | jq -c --arg u "$1" '.list[] | select(.use==$u)'; }
put() { nakar desktop widgets put tide "$1" "$2" >/dev/null; }
clean() { nakar desktop widgets restore tide >/dev/null; sleep .3; }

# Sample data for Up Next: an upcoming alarm and an active timer
now_ms=$(($(date +%s) * 1000))
end_ms=$((now_ms + 1500000))
hour_at=$(date -d '+2 hours' +%H:%M)
mkdir -p "$XDG_CONFIG_HOME/nakar"
cat >"$XDG_CONFIG_HOME/nakar/clock.json" <<EOF
{"alarmList":[{"id":"a1","hour":"$hour_at","days":[0,1,2,3,4,5,6],"name":"Reunión de equipo","on":true,"from":$now_ms}],"timerList":[{"id":"t1","name":"Té verde","total":1800000,"end":$end_ms}]}
EOF
notifies "Correo" "mail-unread" "Mensaje de Ana" "Nos vemos a las cinco"
sleep .4

# ── 1. Load all seven at 1x in light (two batches so they do not overlap) ──
ipc mode set light; sleep .3
put nakar:Calendar '{"x":"left","y":"top","dx":20,"dy":20,"width":280,"height":280}'
put nakar:Music '{"x":"left","y":"top","dx":324,"dy":20,"width":320,"height":156}'
put nakar:Machine '{"x":"left","y":"top","dx":668,"dy":20,"width":320,"height":196}'
put nakar:Next '{"x":"left","y":"top","dx":324,"dy":240,"width":320,"height":184}'
for u in nakar:Calendar nakar:Music nakar:Machine nakar:Next; do
    check "loads $u" '"up":true' which_one "$u"
done
sleep .7; photo light-1x-a

# Real mouse interaction: Music (pause/play and next) and Computer (volume and brightness)
# Free area in Tide: y starts at 50 (top bar), default margin 24
# Musica is at x = 24+324 = 348, y = 50+24+20 = 94 (320x156)
# Play/pause button: approx center x=348+16+84+12+30+6+17 = 513, y=94+16+72 = 182
click 513 182; check "Music pauses with click" '"playing":false'
click 552 182; check "Music goes to the next" '"media":"Bruma"'
click 513 182; check "Music plays again" '"playing":true'

# Computer is at x = 24+668 = 692, y = 50+24+20 = 94 (320x196)
# Volume slider (row 2 of 3): y ≈ 94 + 16 + 48 + 10 + 24 = 192
click 920 192; check "Computer turns up volume with mouse" '"volume":[78][0-9]'
# Brightness slider (row 3 of 3): y ≈ 94 + 16 + 48 + 10 + 48 + 10 + 24 = 250
click 780 250; check "Computer turns down brightness with mouse" '"brightness":[23][0-9]'

# Calendar: start on Sunday option
put nakar:Calendar '{"options":{"start":"domingo"}}'
check "Calendar switches start day to Sunday" '"start":"domingo"' which_one nakar:Calendar

# Dark mode at 1x (batch A)
ipc mode set dark; sleep .6; photo dark-1x-a
ipc mode set light; sleep .3

# ── 2. Batch B at 1x: Note, Cards and Console ──
clean
put nakar:Note '{"x":"left","y":"top","dx":20,"dy":20,"width":260,"height":240}'
put nakar:Letters '{"x":"left","y":"top","dx":304,"dy":20,"width":460,"height":210}'
put nakar:Console '{"x":"left","y":"top","dx":788,"dy":20,"width":380,"height":116}'
for u in nakar:Note nakar:Letters nakar:Console; do
    check "loads $u" '"up":true' which_one "$u"
done
sleep .7

# Note: type with real keyboard and check atomic save to notes.json
# Note is at x = 24+20 = 44, y = 50+24+20 = 94 (260x240)
click 120 180; sleep .2
# h=35 o=24 l=38 a=30
key 35 24 38 30; sleep .7
check "Note saves to notes.json" '"text":"hola"' cat "$XDG_STATE_HOME/nakar/notes.json"

# Cards: hover over the center card so it rises
# Cards is at x = 24+304 = 328, y = 94 (460x210), center x ≈ 558, y ≈ 200
relocate 558 200; sleep .4
photo light-1x-b

# Console: type "volumen 40" + Enter and check that it changes the volume
# Console is at x = 24+788 = 812, y = 94 (380x116), field at y ≈ 131
click 940 131; sleep .2
# v=47 o=24 l=38 u=22 m=50 e=18 n=49 space=57 4=5 0=11 enter=28
key 47 24 38 22 50 18 49 57 5 11 28; sleep .4
check "Console changes the volume" '"volume":40'

# Console: type "modo oscuro" + Enter
# m=50 o=24 d=32 o=24 space=57 o=24 s=31 c=46 u=22 r=19 o=24 enter=28
key 50 24 32 24 57 24 31 46 22 19 24 28; sleep .5
check "Console enables dark mode" '"dark":true' ipc mode status

# What is noted with words appears in Note and in Up Next
ipc orders ask "anota leche" >/dev/null; sleep .6; check "what is said goes after what is written" '"text":"hola.nleche"' cat "$XDG_STATE_HOME/nakar/notes.json"

# Note options (large font + accent color) and Cards (row) in dark at 1x
put nakar:Note '{"options":{"big":true,"color":"accent"}}'
put nakar:Letters '{"options":{"shape":"row"}}'
sleep .6; photo dark-1x-b

# ── 3. Shots at large size (2x exact) in light and dark ──
# Pair 1: Calendar (560x560) + Note (520x480)
clean
ipc mode set light; sleep .3
put nakar:Calendar '{"x":"left","y":"top","dx":40,"dy":40,"width":560,"height":560,"options":{"start":"lunes"}}'
put nakar:Note '{"x":"left","y":"top","dx":640,"dy":40,"width":520,"height":480,"options":{"big":false,"color":"paper"}}'
sleep .7; photo light-big-1
ipc mode set dark; sleep .6; photo dark-big-1

# Pair 2: Music (640x312) + Machine (640x392)
clean
ipc mode set light; sleep .3
put nakar:Music '{"x":"left","y":"top","dx":20,"dy":40,"width":640,"height":312}'
put nakar:Machine '{"x":"left","y":"top","dx":690,"dy":40,"width":640,"height":392}'
sleep .7; photo light-big-2
ipc mode set dark; sleep .6; photo dark-big-2

# Pair 3: Cards (920x420) + Console (760x232)
clean
ipc mode set light; sleep .3
put nakar:Letters '{"x":"left","y":"top","dx":20,"dy":20,"width":920,"height":420,"options":{"shape":"fan"}}'
put nakar:Console '{"x":"left","y":"top","dx":20,"dy":460,"width":760,"height":232}'
sleep .7; photo light-big-3
ipc mode set dark; sleep .6; photo dark-big-3

# Pair 4: Up Next (640x368)
clean
ipc mode set light; sleep .3
put nakar:Next '{"x":"left","y":"top","dx":40,"dy":40,"width":640,"height":368}'
sleep .7; photo light-big-4
ipc mode set dark; sleep .6; photo dark-big-4

# Restore clean state
clean
ipc mode set light; sleep .2
check "Tide is clean" '"list":\[\]' w
