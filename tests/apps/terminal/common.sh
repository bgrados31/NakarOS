mkdir -p "$HOME/project/src"; git init -q -b main "$HOME/project"; echo hello >"$HOME/project/notes.txt"
export USER=${USER:-ana}; cd "$HOME"
# writes a line in the terminal, as if it had been typed
w() { ipc write "$1"$'\n' >/dev/null; }
opens() { start "$@"; check "opens and greets" "$HELLO" 12; }
HELLO='NakarOS'
