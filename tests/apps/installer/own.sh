# Made-up disks and an installation that only moves the bar (tests/installer/rehearsal): this computer is never looked at
export REAL=$NAKAR_BIN NAKAR_BIN=$REPO/tests/installer/rehearsal/nakar PATH=$REPO/tests/installer/rehearsal:$PATH NAKAR_INSTALLER_RUN=$HOME/run
export QML2_IMPORT_PATH=${QT_PLUGIN_PATH%%/plugins*}/qml:$QML2_IMPORT_PATH; mkdir -p "$HOME/run"
make() { probe make "$1"; }
fill() { make 'win.person = "Ana"' >/dev/null; make 'win.user = "ana"' >/dev/null; make 'win.secret = win.again = "perla-1"' >/dev/null; }
answer() { grep -q -- "$1" "$HOME/answers.json"; }
type_word() { local k; for k in "$@"; do key "$k"; done; }
# Every page and every way of installing, at one size
pages() {
    local p w; size "$1"
    for p in language place keyboard computer disk you summary; do ipc open $p >/dev/null; sleep .4; rule "$1 $p"; done
    ipc open disk >/dev/null
    for w in erase replace piece beside; do make "win.way = '$w'" >/dev/null; sleep .3; rule "$1 $w"; done; photo "$1"
    for p in install "done"; do ipc open "$p" >/dev/null; sleep .3; rule "$1 $p"; done
}
