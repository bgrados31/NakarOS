#!/usr/bin/env bash
set -euo pipefail
R="$1/raiz"
mkdir -p "$R/proc/net" "$R/sys/class/power_supply/BAT0" "$R/sys/class/hwmon/hwmon0" "$R/sys/class/drm/card0/device" "$R/applications" "$1/autostart-sys" "$1/autostart-user"

cat >"$R/applications/firefox.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Firefox
Exec=firefox %u
Icon=firefox
EOF

cat >"$R/applications/org.kde.konsole.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Terminal
Exec=konsole
Icon=utilities-terminal
EOF

cat >"$R/applications/org.nakar.files.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Colección
Exec=nakar app files
Icon=org.nakar.files
EOF

cat >"$R/proc/stat" <<'EOF'
cpu  2400 0 800 12000 0 0 0 0 0 0
cpu0 900 0 200 2700 0 0 0 0 0 0
cpu1 700 0 200 2900 0 0 0 0 0 0
cpu2 500 0 200 3100 0 0 0 0 0 0
cpu3 300 0 200 3300 0 0 0 0 0 0
EOF

cat >"$R/proc/cpuinfo" <<'EOF'
processor	: 0
model name	: AMD Ryzen 5 5500U
cpu MHz		: 2600.0

processor	: 1
model name	: AMD Ryzen 5 5500U

processor	: 2
model name	: AMD Ryzen 5 5500U

processor	: 3
model name	: AMD Ryzen 5 5500U
EOF

cat >"$R/proc/meminfo" <<'EOF'
MemTotal:       16384000 kB
MemFree:         3200000 kB
MemAvailable:    7600000 kB
Cached:          3100000 kB
Buffers:          512000 kB
SwapTotal:       4096000 kB
SwapFree:        3800000 kB
EOF

echo "7540.2 14000.0" >"$R/proc/uptime"
echo "0.64 0.52 0.41 2/210 4321" >"$R/proc/loadavg"

cat >"$R/proc/diskstats" <<'EOF'
 259 0 nvme0n1 400 0 18000 0 200 0 9000 0 0 0 0
 259 1 nvme0n1p1 400 0 18000 0 200 0 9000 0 0 0 0
EOF

cat >"$R/statvfs.json" <<'EOF'
{"used": 148000000000, "total": 512000000000}
EOF

cat >"$R/proc/net/dev" <<'EOF'
Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo:   12000     100    0    0    0     0          0         0    12000     100    0    0    0     0       0          0
wlp2s0: 1500000    1200    0    0    0     0          0         0   420000     600    0    0    0     0       0          0
EOF

echo "k10temp" >"$R/sys/class/hwmon/hwmon0/name"
echo "56000" >"$R/sys/class/hwmon/hwmon0/temp1_input"
echo "0x1002" >"$R/sys/class/drm/card0/device/vendor"
echo "28" >"$R/sys/class/drm/card0/device/gpu_busy_percent"
echo "640000000" >"$R/sys/class/drm/card0/device/mem_info_vram_used"
echo "2147483648" >"$R/sys/class/drm/card0/device/mem_info_vram_total"

echo "Battery" >"$R/sys/class/power_supply/BAT0/type"
echo "78" >"$R/sys/class/power_supply/BAT0/capacity"
echo "Discharging" >"$R/sys/class/power_supply/BAT0/status"
echo "9200000" >"$R/sys/class/power_supply/BAT0/power_now"
echo "32000000" >"$R/sys/class/power_supply/BAT0/energy_now"
echo "42000000" >"$R/sys/class/power_supply/BAT0/energy_full"

mkproc() {
    local pid=$1 comm=$2 state=$3 ppid=$4 uid=$5 rss=$6 ticks=$7 cmd=$8
    local d="$R/proc/$pid"
    mkdir -p "$d"
    echo "$pid ($comm) $state $ppid 1 1 0 -1 0 0 0 0 0 $ticks 0 0 0 20 0 4 0 100 100000 0" >"$d/stat"
    printf 'Name:\t%s\nUid:\t%s\t%s\t%s\t%s\nVmRSS:\t%s kB\n' "$comm" "$uid" "$uid" "$uid" "$uid" "$rss" >"$d/status"
    printf '%s' "$cmd" | tr ' ' '\0' >"$d/cmdline"
    printf 'read_bytes: 16384\nwrite_bytes: 8192\n' >"$d/io"
}

# Firefox with 3 processes grouped into a single row
mkproc 2001 ".firefox-wrappe" S 1 1000 420000 320 "/nix/store/x/.firefox-wrapped"
mkproc 2002 "Web Content" S 2001 1000 280000 180 "/nix/store/x/firefox -contentproc 1"
mkproc 2003 "Web Content" S 2001 1000 190000 90 "/nix/store/x/firefox -contentproc 2"

# Collection (NakarOS) and Terminal
mkproc 2101 "quickshell" S 1 1000 145000 85 "quickshell -p /share/nakar/apps/files/shell.qml"
mkproc 2201 "konsole" S 1 1000 62000 30 "/usr/bin/konsole"

# Frozen process ignoring SIGTERM (to test "Force Quit")
mkproc 3001 "exportador" D 1 1000 98000 12 "/usr/bin/exportador --slow"
touch "$R/proc/3001/ignores_term"

# What starts Firefox, so its priority can be changed; and what each program moves
echo "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-firefox-1.scope" | tee "$R/proc/2001/cgroup" "$R/proc/2002/cgroup" >"$R/proc/2003/cgroup"
mkdir -p "$R/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/app-firefox-1.scope"
echo '{"2001":{"net":1200000,"gpu":12.5},"2101":{"net":24000,"gpu":1.5}}' >"$R/usage.json"

# Services: of the system and of the person
service() { printf 'Id=%s.service\nDescription=%s\nLoadState=loaded\nActiveState=%s\nSubState=%s\nType=simple\nControlGroup=\nCanStart=yes\nCanStop=yes\nRefuseManualStart=no\nRefuseManualStop=no\n\n' "$@"; }
{ service bluetooth "Bluetooth service" active running; service cups "CUPS Scheduler" active running; service sshd "OpenSSH Daemon" inactive dead; service backup "Nightly backup" failed failed; service NetworkManager "Network Manager" active running; } >"$R/services.txt"
{ service pipewire "PipeWire Multimedia Service" active running; service syncthing "Syncthing" active running; service notes-sync "Notes synchronization" inactive dead; } >"$R/services-user.txt"

# Protected system processes and processes from another user
mkproc 1001 "kwin_wayland" S 1 1000 164000 110 "kwin_wayland"
mkproc 1002 "pipewire" S 1 1000 24000 25 "pipewire"
mkproc 500 "sshd" S 1 0 9200 8 "/usr/sbin/sshd"

# Autostart (system and user)
cat >"$1/autostart-sys/syncthing.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Syncthing
Exec=syncthing --no-browser
Hidden=false
EOF

cat >"$1/autostart-sys/plasma-polkit.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Polkit
Exec=polkit-kde-authentication-agent-1
Hidden=false
EOF

cat >"$1/autostart-user/notas.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Notas rápidas
Exec=nakar app notes
Hidden=false
EOF
