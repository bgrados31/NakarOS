# From "Colección": the test folder, fake apps that log what they receive to ~/open.log, and a similar terminal
M=$F/mezcla; T=$HOME/.local/share/Trash; L=$HOME/open.log; : >"$L"
mkdir -p "$HOME/bin" "$HOME/.local/share/applications"
cat >"$HOME/bin/apuntar" <<S
#!/bin/sh
{ printf '%s' "\$(basename "\$0")"; [ "\$(basename "\$0")" = terminal ] && printf ' |%s' "\$PWD"; printf ' |%s' "\$@"; echo; } >>"$L"
S
chmod +x "$HOME/bin/apuntar"; for n in terminal probe otra; do ln -s apuntar "$HOME/bin/$n"; done
for n in probe otra; do printf '[Desktop Entry]\nType=Application\nName=App %s\nExec=%s %%F\nMimeType=text/plain;image/png;application/zip;application/x-shellscript;text/x-python;\n' $n "$HOME/bin/$n" >"$HOME/.local/share/applications/$n.desktop"; done
printf '[Default Applications]\ntext/plain=probe.desktop\nimage/png=probe.desktop\napplication/zip=probe.desktop\n' >"$HOME/.config/mimeapps.list"
export PATH=$HOME/bin:$PATH TERMINAL=terminal; mkdir "$HOME/sistema"      # only file types are used from the computer
for d in ${XDG_DATA_DIRS//:/ }; do [ -d "$d/mime" ] && { ln -s "$d/mime" "$HOME/sistema/mime"; break; }; done; export XDG_DATA_DIRS=$HOME/sistema
act() { probe act "$1" >/dev/null; sleep "${2:-.3}"; }
cd_() { probe cd "$1" >/dev/null; sleep "${2:-.6}"; }
sel() { probe sel "$(IFS="|"; echo "$*")" >/dev/null; sleep .15; }
write() { probe write "$1" >/dev/null; sleep "${2:-.6}"; }
names() { probe names; }
order() { equal "$1" "$2" names; }
presses() { key "$@"; sleep .25; }
# the center of a card; with two numbers, offset from its corner
at() { local r; r=($(probe rect "$1")); if [ $# -gt 1 ]; then echo $((r[0] + $2)) $((r[1] + $3)); else echo $((r[0] + r[2] / 2)) $((r[1] + r[3] / 2)); fi; }
open() { local i; for i in $(seq 25); do grep -qF -- "$2" "$L" && { ok "$1"; return; }; sleep .1; done; ko "$1" "$(tail -3 "$L" | tr '\n' ' ')"; }
has() { local i; for i in $(seq 25); do [ -e "$2" ] && { ok "$1"; return; }; sleep .1; done; ko "$1" "missing $2"; }
none() { local i; for i in $(seq 25); do [ ! -e "$2" ] && { ok "$1"; return; }; sleep .1; done; ko "$1" "still exists: $2"; }
printf '[MIME Cache]\n%s' "$(for t in text/plain image/png application/zip application/x-shellscript text/x-python; do echo "$t=probe.desktop;otra.desktop;"; done)" >"$HOME/.local/share/applications/mimeinfo.cache"
printf 'XDG_%s_DIR="$HOME/%s"\n' DESKTOP Escritorio DOWNLOAD Descargas DOCUMENTS Documentos PICTURES Imágenes MUSIC Música VIDEOS Vídeos >"$HOME/.config/user-dirs.dirs"
CTRL=29 SHIFT=42 ALT=56 ESC=1 ENTER=28 DEL=111
