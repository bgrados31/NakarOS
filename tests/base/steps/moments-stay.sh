# NEEDS: ENTERS=1
# What the theme shows when leaving goes on while the computer turns off: a picture of it is taken first.
now() { ipc moments status; }
ask() { python3 -c 'import os,socket,sys; s=socket.socket(socket.AF_UNIX); s.connect(os.environ["XDG_RUNTIME_DIR"]+"/nakar-shell.sock"); s.sendall(b"call "+sys.argv[1].encode()+b" {\"id\":1}\n"); print(s.recv(4096).decode())' "$1"; }
cp -r --no-preserve=mode "$NAKAR_DATA/themes/tide" "$HOME/stays"
python3 - "$HOME/stays/theme.json" <<'P'
import json, sys
t = json.load(open(sys.argv[1])); t["moments"] = {"leave": "Moment.qml", "off": {"layers": [{"from": "leave", "fit": "cover"}]}}; json.dump(t, open(sys.argv[1], "w"))
P
check "a theme may ask for it" '"ok":true' nakar desktop themes screens-check "$HOME/stays"
ipc theme set "$HOME/stays" >/dev/null; check "it is there" '"theme":"stays"' now
rm -f "$XDG_RUNTIME_DIR/nakar-left.png"; ask session.shutdown >/dev/null
check "it says goodbye" '"now":"leave","what":"shutdown"' now
check "and turns off" 'session shutdown' st
check "with its picture taken" ', 1080)' python3 -c 'import os; from PIL import Image; print(Image.open(os.environ["XDG_RUNTIME_DIR"] + "/nakar-left.png").size)'
cp "$XDG_RUNTIME_DIR/nakar-left.png" "$OUT/left.png"
