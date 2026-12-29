# The wallpaper that moves: it is seen moving, by day and at night, and stops when nobody can see it.
moving() { spectacle -b -n -f -o "$OUT/a.png" >/dev/null 2>&1; sleep 1; spectacle -b -n -f -o "$OUT/b.png" >/dev/null 2>&1; python3 -c "
import subprocess as p,sys
a,b=(p.run(['ffmpeg','-v','error','-i',f'$OUT/{n}.png','-vf','crop=iw:ih*0.6:0:ih*0.2,scale=80:40','-f','rawvideo','-pix_fmt','gray','-'],capture_output=True).stdout for n in 'ab')
print(sum(abs(x-y) for x,y in zip(a,b))/len(a))"; }
seen() { local n; n=$(moving); if awk -v n="$n" "BEGIN{exit !(n $2 0.3)}"; then ok "$1 ($n)"; else ko "$1" "$n"; fi; }
seen "a picture is still" "<"
ipc wallpaper set theme:alive; sleep 3; photo day; seen "the video moves" ">"
ipc mode set dark; sleep 3; photo night; seen "at night too" ">"
cp "$NAKAR_DATA/themes/tide/wallpapers/spring-tide.mp4" "$HOME/mío 1.mp4"; nakar background "$HOME/mío 1.mp4"; sleep 3; photo own; seen "one's own too" ">"
ffmpeg -v error -y -ss 2 -t 3 -i "$NAKAR_DATA/themes/tide/wallpapers/spring-tide.mp4" -vf scale=480:-2,fps=10 "$HOME/mío.gif"; nakar background "$HOME/mío.gif"; sleep 3; photo gif; seen "a GIF" ">"
nakar background theme; sleep 1.5; seen "and back to a picture, still" "<"
