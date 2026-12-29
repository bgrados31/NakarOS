# Made-up disks and an installation that only moves the bar (tests/installer/rehearsal): this computer is never looked at
export REAL=$NAKAR_BIN NAKAR_BIN=$REPO/tests/installer/rehearsal/nakar PATH=$REPO/tests/installer/rehearsal:$PATH NAKAR_INSTALLER_RUN=$HOME/run
export QML2_IMPORT_PATH=${QT_PLUGIN_PATH%%/plugins*}/qml:$QML2_IMPORT_PATH; mkdir -p "$HOME/run"
make() { probe make "$1"; }
go() { ipc open "$1" >/dev/null; sleep "${2:-.9}"; }
next() { ipc next >/dev/null; check "$1" "\"page\":\"$1\""; }
fill() { make 'win.person = "Ana Torres"' >/dev/null; make 'win.secret = win.again = "perla-1"' >/dev/null; }
press() { local i w; for i in 1 2 3 4 5 6; do w=$(probe where "$1"); [ -n "$w" ] && { click $w; sleep .4; return; }; sleep .2; done; ko "there is a «$1» to press" "$(st)"; }
answer() { grep -q -- "$1" "$HOME/answers.json"; }
type_word() { local k; for k in "$@"; do key "$k"; done; }
fits() { local i v; for i in 1 2 3 4 5 6; do v=$(probe cut); [ -z "$v" ] && { ok "all of it is read: $1"; return; }; sleep .2; done; ko "$1" "$v"; }
networks() { make 'win.air.pretend = { wifi: true, wired: false, list: [{ name: "Casa Lagunas", strength: 0.9, secure: true, known: false, connected: '"${1:-false}"' }, { name: "Biblioteca", strength: 0.5, secure: true, known: false, connected: false }, { name: "Café Central", strength: 0.4, secure: false, known: false, connected: false }] }' >/dev/null; }
# Every page, at one size
pages() {
    local p; size "$1"
    for p in language place keyboard connection computer cards programs disk you summary install "done"; do go $p; [ $p = computer ] && sleep 2.6; fits "$1 $p"; done
}
