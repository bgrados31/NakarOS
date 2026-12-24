export NAKAR_GALLERY=file://$F/gallery
OWN=$HOME/.local/share/nakar
make() { probe make "$1" >/dev/null; }
see() { make "win.open(win.all.find(p => p.kind === '$1' && p.id === '$2' && p.own === ${3:-false}))"; sleep .3; }
