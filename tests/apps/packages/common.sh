# From Paquetes: the test archives in Downloads and the hook commands
mkdir -p "$HOME"/{Descargas,Documentos,Escritorio}; D=$HOME/Descargas; cp -a "$F"/*.{zip,7z,gz,zip.*} "$D/" 2>/dev/null; cp -a "$F/sueltos" "$HOME/Documentos/Mis cosas"
printf 'XDG_%s_DIR="$HOME/%s"\n' DESKTOP Escritorio DOWNLOAD Descargas DOCUMENTS Documentos >"$HOME/.config/user-dirs.dirs"
act() { probe act "$1" >/dev/null; sleep "${2:-.3}"; }
sel() { probe sel "$(IFS="|"; echo "$*")" >/dev/null; sleep .15; }
write() { probe write "$1" >/dev/null; sleep "${2:-.6}"; }
presses() { key "$@"; sleep .25; }
order() { equal "$1" "$2" probe names; }
at() { local r; r=($(probe rect "$1")); echo $((r[0] + r[2] / 2)) $((r[1] + r[3] / 2)); }
has() { local i; for i in $(seq 25); do [ -e "$2" ] && { ok "$1"; return; }; sleep .1; done; ko "$1" "$2 is missing"; }
none() { local i; for i in $(seq 25); do [ ! -e "$2" ] && { ok "$1"; return; }; sleep .1; done; ko "$1" "still exists: $2"; }
inside() { 7z l -ba -slt ${3:+-p"$3"} "$2" | sed -n 's/^Path = //p' | grep -qxF "$1"; }
CTRL=29 SHIFT=42 ALT=56 ESC=1 ENTER=28 DEL=111 BACKSPACE=14 SPACE=57
