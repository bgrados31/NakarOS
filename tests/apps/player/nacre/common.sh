cp -a "$F/Music" "$HOME/Music"; M=$HOME/Music
ver() { probe ver "$1"; }                               # an expression: win, l (the library), c (the face)
section() { key 29+$(($1 + 1)); sleep .25; }             # Ctrl+1…5
list() { check "reads the music" '"ready":true,"songs":9'; }
