# Test audio files in folder $1: with and without tags, various types, one broken and one without extension.
set -eu; F=$1/música; mkdir -p "$F" "$1/larga"; cd "$1"
ff() { ffmpeg -loglevel error -nostdin -y "$@"; }
ff -f lavfi -i testsrc2=s=500x500:d=1 -frames:v 1 art.png
ff -f lavfi -i sine=f=440:d=20 -i art.png -map 0 -map 1 -c:v copy -id3v2_version 3 -disposition:v attached_pic \
    -metadata title="Canción con carátula" -metadata artist="Agente QA" -metadata album="Episodio 9" "$F/01 Con carátula.mp3"
ff -f lavfi -i sine=f=660:d=3 "$F/02 Sin etiquetas, nombre larguísimo para ver cómo se recorta el título.flac"
ff -f lavfi -i sine=f=330:d=4 "$F/03 tono.ogg"; ff -f lavfi -i sine=f=550:d=4 "$F/04 tono.WAV"; ff -f lavfi -i sine=f=500:d=4 -c:a aac "$F/05 tono.m4a"
head -c 4000 /dev/urandom >"$F/06 roto.mp3"; cp "$F/03 tono.ogg" "$F/sin_extension"; ff -f lavfi -i sine=f=330:d=30 larga/larga.ogg
