cp -a "$F/Pictures" "$F/Videos" "$HOME/"; P=$HOME/Pictures
ver() { probe ver "$1"; }                                # an expression: win, l (the library), c (the face), e (the editor)
dead() { ! alive; }
section() { key 29+$(($1 + 1)); sleep .3; }               # Ctrl+1…4
list() { check "reads the photos" '"ready":true,"photos":12'; }
