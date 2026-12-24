# Isolated environment with fake /proc and /sys and its own autostart (never touches real computer processes or config).
export NAKAR_ACTIVITY_ROOT="$F/raiz"
export NAKAR_ACTIVITY_UID=1000
export NAKAR_AUTOSTART_SYS="$F/autostart-sys"
mkdir -p "$HOME/.config/autostart"
cp -a "$F/autostart-user/"*.desktop "$HOME/.config/autostart/"
make() { probe make "$1"; }
