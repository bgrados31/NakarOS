# Helpers for the desktop tests. They go before each session's steps.
ipc() { quickshell ipc --pid $Q call "$@" 2>&1; }
control() { python3 "$REPO/tests/apps/control.py" "$@"; }
key() { control key "$@"; }; click() { control click "$@"; }; relocate() { control relocate "$@"; }; drag() { control drag "$@"; }
right() { BUTTON=right control click "$@"; }
photo() { spectacle -b -n -f -o "$OUT/$1.png" >/dev/null 2>&1; }
# notifies APP ICON TITLE TEXT [ACTION TEXT…]     URG=2, urgent
notifies() { local a=$1 i=$2 t=$3 x=$4; shift 4; busctl --user call -- org.freedesktop.Notifications /org/freedesktop/Notifications org.freedesktop.Notifications Notify 'susssasa{sv}i' "$a" 0 "$i" "$t" "$x" $# "$@" $([ -n "${URG:-}" ] && echo "1 urgency y $URG" || echo 0) -1 >/dev/null 2>&1; }
ok() { echo "  ✔ $1"; }
ko() { echo "  ✘ $1  ($2)"; }
st() { ipc panel status; }
# wait up to WAIT seconds (4) for `st` (or the command after it) to print PATTERN
check() { local n=$1 p=$2 i; shift 2; [ $# = 0 ] && set -- st; for i in $(seq 30); do "$@" | grep -q -- "$p" && { ok "$n"; return; }; sleep .12; done; ko "$n" "$("$@" | cut -c1-400)"; }
no() { local n=$1 p=$2 i; shift 2; [ $# = 0 ] && set -- st; for i in $(seq 30); do "$@" | grep -q -- "$p" || { ok "$n"; return; }; sleep .12; done; ko "$n" "$("$@" | cut -c1-400)"; }
panel() { ipc panel open "$1"; check "opens $1" "\"panel\":\"$1\""; sleep .8; }
