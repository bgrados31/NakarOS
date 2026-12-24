# NEEDS: MEDIA=1
# NEEDS: LIMIT=100
# Real music (nakar music, without sound) controlled from the control center: what the island says is what the service does.
export NAKAR_MUSIC_SINK=fakesink NAKAR_MUSIC_IDLE_SECS=0 XDG_MUSIC_DIR="$HOME/Música"
export GST_PLUGIN_SYSTEM_PATH_1_0; GST_PLUGIN_SYSTEM_PATH_1_0=$(nix eval --raw --impure --expr "let p = (builtins.getFlake \"$REPO\").inputs.nixpkgs.legacyPackages.x86_64-linux; in p.lib.makeSearchPath \"lib/gstreamer-1.0\" (with p.gst_all_1; [gstreamer.out gst-plugins-base gst-plugins-good gst-plugins-bad gst-plugins-ugly])" 2>/dev/null)
mkdir -p "$XDG_MUSIC_DIR"
for n in Uno Dos Tres; do ffmpeg -v error -f lavfi -i anullsrc=r=44100:cl=mono -t 90 -metadata title="$n" -metadata artist=Prueba "$XDG_MUSIC_DIR/$n.flac"; done
engine() { nakar music state; }
says() { ipc panel status | grep -o '"media":"[^"]*"\|"playing":[a-z]*' | tr '\n' ' '; }
# starting and playing at the same time, several times: the "now playing" notification must not get lost on the way
for v in 1 2 3 4 5 6; do
    nakar music play "$XDG_MUSIC_DIR"/{Uno,Dos,Tres}.flac >/dev/null 2>&1
    check "start $v: the service plays" '"status":"playing"' engine; check "start $v: and the desktop knows" '"playing":true' says
    [ $v = 6 ] || { nakar music quit >/dev/null 2>&1; for i in $(seq 40); do pgrep -u "$(id -u)" -f "^$HOME/bin/nakar music serve" >/dev/null || break; sleep .05; done; }
done
check "shows its title" '"media":"Uno"' says
ipc panel open control; check "opens control" '"panel":"control"'; sleep .9; photo music
click 1302 482; check "pause" '"status":"paused"' engine; check "and is shown paused" '"playing":false' says
click 1302 482; check "follows" '"status":"playing"' engine; check "and is shown playing" '"playing":true' says
click 1342 480; check "next" '"media":"Dos"' says
click 1262 480; check "previous" '"media":"Uno"' says
click 1180 523; check "seek through the song" '"posMs":[3-6][0-9][0-9][0-9][0-9]\b' engine; photo jump
nakar music pause >/dev/null; check "if paused from outside, notices" '"playing":false' says
ipc orders run play; check "the keyboard key resumes it" '"status":"playing"' engine
nakar music quit >/dev/null; check "when closing the service, the island goes away" '"media":""' says
