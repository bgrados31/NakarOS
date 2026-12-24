# In this app, documents are in their usual place
X=$HOME/Documents; mkdir -p "$X" "$HOME/Downloads" "$HOME/Desktop"; mv "$F"/* "$X/"
ESC=1 TAB=15 BACKSPACE=14 ENTER=28 CTRL=29 SHIFT=42 SPACE=57 DEL=111 START=102 END=107 UP=103 DOWN=108 RIGHT=106 LEFT=105 PAGEUP=104 PAGEDOWN=109 F5=63 F3=61 F11=87
act() { probe act "$1" >/dev/null; sleep "${2:-.25}"; }
ver() { probe ver "$1"; }
sel() { probe sel "$1" >/dev/null; sleep .1; }
write() { probe write "$1" >/dev/null; sleep "${2:-.3}"; }
respond() { probe respond "$1" >/dev/null; sleep "${2:-.4}"; }
# to a point on a page (0…1): clic $(en 3 0.2 0.1)
en() { probe dot "$@"; }
doc() { probe open "$X/$1" >/dev/null; check "opens $1" "\"file\":\"$1\",\"ready\":true,\"bad\":\"\"" 6; sleep "${2:-.4}"; }
fails() { probe open "$X/$1" >/dev/null; check "$1: $2" "\"file\":\"$1\",\"ready\":true,\"bad\":\"$2\"" 6; }
copied() { equal "$1" "$2" wl-paste -n; }
# "where to save" and "which file": answers whatever `chooses` says, without opening Collection
export FOR_REAL=$NAKAR_BIN
cat >"$HOME/nakar" <<'N'
#!/bin/sh
if [ "$1 $2" = "app files" ] && [ -n "$NAKAR_CHOOSE" ]; then echo "$NAKAR_CHOOSE|$NAKAR_CHOOSE_NAME" >>"$HOME/pedido"; [ -s "$HOME/elegido" ] && mv "$HOME/elegido" "$NAKAR_CHOOSE_OUTPUT"; exit; fi
exec "$FOR_REAL" "$@"
N
chmod +x "$HOME/nakar"; NAKAR_BIN=$HOME/nakar
chooses() { local l=""; for i in "$@"; do l="$l${l:+,}\"$i\""; done; printf '{"paths":[%s]}' "$l" >"$HOME/elegido"; }
pages() { pdfinfo "$1" 2>/dev/null | sed -n 's/^Pages: *//p'; }
wait_for() { local i; for i in $(seq 40); do [ -s "$1" ] && return; sleep .1; done; }
