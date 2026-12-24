# A test Pictures folder in $1: dates in names, folders, a memory from a year ago, a broken one and a video.
set -eu; cd "$1"; mkdir -p Pictures/{Playa,Perros,Screenshots} Videos
ff() { ffmpeg -loglevel error -nostdin -y "$@"; }
one() { magick -size "$2" gradient:"$3" -quality 88 "Pictures/$1"; }
one "IMG_20260114_101500.jpg" 1200x800 '#0b6e8f-#ffd9a8' & one "IMG_20260114_111500.jpg" 800x1200 '#ff7d66-#132a4a' & one "IMG_20260302_090000.jpg" 1000x1000 '#2f7d4f-#e8f3d0' &
one "Playa/IMG_20250610_120000.jpg" 1600x900 '#36c-#fe9' & one "Playa/IMG_20250610_121000.jpg" 1600x900 '#39c-#fea' & one "Playa/IMG_20250610_122000.jpg" 900x1600 '#3cc-#feb' &
one "Perros/IMG_20240301_100000.jpg" 640x480 '#864-#fed' & one "Perros/IMG_20240302_100000.png" 640x480 '#468-#def' &
one "Screenshots/Screenshot_20260110_080000.png" 1400x860 '#223-#445' & one "IMG_$(date -d '1 year ago' +%Y%m%d)_150000.jpg" 1200x900 '#a4c-#fce' &
ff -f lavfi -i testsrc2=s=640x360:d=6 -f lavfi -i sine=d=6 -shortest "Videos/VID_20260201_200000.mp4" &
wait; head -c 5000 /dev/urandom >"Pictures/rota.jpg"
