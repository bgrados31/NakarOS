# The picker, as people know it from Windows: letting go takes it, and nothing it shows leaves the screen or covers something else, wherever the area is.
# NEEDS: LIMIT=90
shots() { ls "$HOME"/*/Capturas/*.png 2>/dev/null | wc -l; }
size() { python3 -c 'import sys; from PIL import Image; i=Image.open(sys.argv[1]); print(*i.size, i.convert("RGBA").getpixel((1, 1))[3], i.convert("RGBA").getpixel((i.width // 2, i.height // 2))[3])' "$1"; }
last() { ipc capture status | jq -r .toast.path; }
pick() { ipc capture start "$1"; for i in $(seq 30); do ipc capture status | grep -q '"active":true' && break; sleep .1; done; sleep .35; }
wl-copy >/dev/null 2>&1 <<<nothing

# ── an area: letting go is enough ──
key 99; check "Print Screen opens it" '"active":true,"mode":"zone"' ipc capture status; sleep .4; photo picker-start
drag 300 200 700 500; sleep .9
check "letting go takes it" '"kind":"image"' ipc capture status
check "copied and saved by itself" '"saved":true,"copied":true' ipc capture status
[ "$(shots)" = 1 ] && ok "in Pictures" || ko "in Pictures" "$(shots)"
[ "$(size "$(last)" | cut -d' ' -f1,2)" = "400 300" ] && ok "with its size" || ko "with its size" "$(size "$(last)")"
check "and the clipboard has it" image/png wl-paste -l; photo toast
ipc capture throwAway; sleep .8; [ "$(shots)" = 0 ] && ok "deleting it takes it to the trash" || ko "deleting it takes it to the trash" "$(shots)"
ls "$HOME"/.local/share/Trash/files/*.png >/dev/null 2>&1 && ok "from where it can come back" || ko "from where it can come back" ""
# A click without dragging is not an area
pick zone; click 600 400; sleep .3; check "a click alone takes nothing" '"active":true' ipc capture status; key 1; sleep .3

# ── what it says, at every edge ──
n=0; for a in "500 0 900 60" "300 800 1000 859" "0 300 200 500" "1200 300 1399 600" "0 0 1399 859" "2 2 300 200" "1100 700 1398 858"; do
    n=$((n + 1)); pick zone; drag $a 29; sleep .35; photo edge-$n; key 1; sleep .15
done
pick record; drag 500 780 900 850; sleep .3; photo edge-video; key 1; sleep .2

# ── drawn by hand, and the text there is ──
pick free; drag 700 200 900 420; sleep .3; check "a straight line is not a shape" '"active":true' ipc capture status; key 1
notifies Test dialog-information "Hello from NakarOS" "The quick brown fox jumps"; sleep .8
pick text; photo picker-text; drag 940 74 1395 300; sleep 3
wl-paste -n | grep -q "quick brown" && ok "copies the text of an area" || ko "copies the text of an area" "$(wl-paste -n | head -3)"
photo text-copied

# ── the bar ──
pick zone; key 32; sleep .3; photo picker-wait; key 32
key 4; sleep .9; check "the whole screen, at once" '"kind":"image","path":".*","width":1400' ipc capture status; ipc capture dismiss
ipc capture prefer '{"autosave":false,"careful":true}'; pick zone; drag 300 200 700 500; sleep .4
check "who prefers it corrects it first" '"active":true' ipc capture status; key 28; sleep .8
check "and saves only what they want" '"saved":false,"copied":true' ipc capture status; photo toast-unsaved
key 125+99; sleep 1; check "Super+Print Screen, all of it" '"width":1400' ipc capture status
