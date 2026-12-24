# Gallery test files in folder $1: odd names, animated, broken, huge and videos.
set -eu; F=$1; mkdir -p "$F"; cd "$F"
ff() { ffmpeg -loglevel error -nostdin -y "$@"; }
ff -f lavfi -i testsrc2=s=800x600 -frames:v 1 "a normal.png"
for n in "b foto#1.png" "c ¿qué?.png" "d 100%.png" .oculta.png "z odd.unknown"; do cp "a normal.png" "$n"; done
ff -f lavfi -i testsrc2=s=640x480 -frames:v 1 "e Mixta.Jpg" &
ff -f lavfi -i testsrc2=s=200x150:d=2:r=10 "f anim.gif" &
ff -f lavfi -i testsrc2=s=200x150:d=1:r=10 -loop 0 "f2 anim.webp" &
echo '<svg xmlns="http://www.w3.org/2000/svg" width="300" height="200"><rect width="300" height="200" fill="#ff4655"/></svg>' >"f3 vector.svg"
head -c 5000 /dev/urandom >"g rota.png"; head -c 5000 /dev/urandom >"k roto.mp4"
ff -f lavfi -i color=c=0x22ffc5:s=12000x9000 -frames:v 1 "h enorme.png" &
magick -size 20000x15000 xc:"#d39cf2" -quality 80 "h2 gigante.jpg" &
ff -f lavfi -i testsrc2=s=640x360:d=3 -c:v mpeg4 "i vídeo.avi" &
ff -f lavfi -i testsrc2=s=640x360:d=3 -f lavfi -i sine=d=3 -shortest "j vídeo.mp4" &
for ext in avif heic heif jxl; do magick "a normal.png" "y prueba.$ext" & done
wait
