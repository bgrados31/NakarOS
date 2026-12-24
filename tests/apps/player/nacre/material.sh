# A test Music folder in $1: two albums, a loose untagged song, a broken one, lyrics and a playlist.
set -eu; cd "$1"; mkdir -p Music/A Music/B Music/Listas
ff() { ffmpeg -loglevel error -nostdin -y "$@"; }
magick -size 300x300 gradient:'#0b6e8f-#ffd9a8' a.jpg; magick -size 300x300 gradient:'#3a1c8c-#ff4d8d' b.jpg
one() { ff -f lavfi -i "sine=f=$((200 + $3 * 40)):d=${9:-40}" -i "$1.jpg" -map 0 -map 1 -c:v copy -b:a 32k -id3v2_version 3 -disposition:v attached_pic \
    -metadata title="$4" -metadata artist="$5" -metadata album="$6" -metadata album_artist="$7" -metadata track="$3" -metadata genre="$8" -metadata date=2024 "Music/$2/$3.mp3"; }
one a A 1 "Alba" "Marina" "Orilla" "Marina" Indie & one a A 2 "Bruma" "Marina" "Orilla" "Marina" Indie & one a A 3 "Cala" "Marina feat. Teo Ñu" "Orilla" "Marina" Indie &
one b B 1 "Dársena" "Teo Ñu" "Puerto" "Teo Ñu" Rock & one b B 2 "Espigón" "Teo Ñu" "Puerto" "Teo Ñu" Rock 3 & one b B 3 "Faro" "Teo Ñu" "Puerto" "Teo Ñu" Rock 3 &
ff -f lavfi -i sine=f=900:d=30 "Music/07 - Gaviota suelta.ogg" & ff -f lavfi -i anullsrc=r=8000:cl=mono -t 1500 -c:a libopus -b:a 6k "Music/Pódcast largo.opus" &
wait; head -c 4000 /dev/urandom >"Music/rota.mp3"
printf '[ar:Marina]\n[00:01.00]Primera línea\n[00:03.00]Segunda línea\n[00:30.00]Última\n' >Music/A/1.lrc
printf '#EXTM3U\n../A/2.mp3\n../B/1.mp3\n../not-found.mp3\n' >"Music/Listas/Para trabajar.m3u8"
