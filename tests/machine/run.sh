#!/usr/bin/env bash
# Integration tests for `nakar machine`.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"

root_repo=$(cd "$(dirname "$0")/../.." && pwd)
target_dir=${CARGO_TARGET_DIR:-/tmp/nakar-target-watchers}
cmd=()

if [[ -n ${NAKAR_BIN:-} ]]; then
    cmd=("$NAKAR_BIN" machine)
elif [[ -x $target_dir/debug/nakar ]]; then
    cmd=("$target_dir/debug/nakar" machine)
elif [[ -x $target_dir/debug/examples/nakar-machine ]]; then
    cmd=("$target_dir/debug/examples/nakar-machine")
else
    if (cd "$root_repo" && nix develop -c env CARGO_TARGET_DIR="$target_dir" \
        cargo build --manifest-path rust/Cargo.toml -p nakar >/dev/null 2>&1); then
        cmd=("$target_dir/debug/nakar" machine)
    else
        (cd "$root_repo" && nix develop -c env CARGO_TARGET_DIR="$target_dir" \
            cargo build --manifest-path rust/Cargo.toml -p nakar-machine --example nakar-machine)
        cmd=("$target_dir/debug/examples/nakar-machine")
    fi
fi

work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
failures=0

write() {
    local path=$1 content=$2
    mkdir -p "$(dirname "$path")"
    printf '%b' "$content" >"$path"
}

proc_base() {
    local dir=$1 ram_mb=$2 cores=$3
    write "$dir/proc/meminfo" "MemTotal: $((ram_mb * 1024)) kB\n"
    local cpu=""
    for ((i = 0; i < cores; i++)); do
        cpu+="processor\t: $i\nmodel name\t: CPU\n\n"
    done
    write "$dir/proc/cpuinfo" "$cpu"
}

battery() {
    local dir=$1
    write "$dir/sys/class/power_supply/BAT0/type" "Battery\n"
    write "$dir/sys/class/power_supply/BAT0/present" "1\n"
}

check() {
    local name=$1 expr=$2
    shift 2
    local output code=0
    output=$(env -u NAKAR_LEVEL -u LIBGL_ALWAYS_SOFTWARE -u XDG_STATE_HOME "$@" "${cmd[@]}" "${EXTRA_ARGS[@]}") || code=$?
    if [[ $code -ne 0 ]]; then
        echo "✘ $name (code $code)"
        failures=$((failures + 1))
        return
    fi
    if [[ $(printf '%s\n' "$output" | wc -l) -ne 1 ]]; then
        echo "✘ $name (not a single line): $output"
        failures=$((failures + 1))
        return
    fi
    if printf '%s\n' "$output" | jq -e "$expr" >/dev/null 2>&1; then
        echo "✔ $name"
    else
        echo "✘ $name -> $output"
        failures=$((failures + 1))
    fi
}

# 1. Intel Iris Xe + NVIDIA (hybrid laptop)
d=$work/hibrido
proc_base "$d" 24000 16
battery "$d"
write "$d/sys/class/drm/card0/device/vendor" "0x10de\n"
write "$d/sys/class/drm/card0/device/device" "0x28e1\n"
write "$d/sys/class/drm/card0/device/boot_vga" "0\n"
write "$d/sys/class/drm/card0/device/uevent" "DRIVER=nvidia\nPCI_SLOT_NAME=0000:01:00.0\n"
write "$d/sys/class/drm/card1/device/vendor" "0x8086\n"
write "$d/sys/class/drm/card1/device/device" "0xa7a0\n"
write "$d/sys/class/drm/card1/device/boot_vga" "1\n"
write "$d/sys/class/drm/card1/device/uevent" "DRIVER=i915\nPCI_SLOT_NAME=0000:00:02.0\n"
EXTRA_ARGS=(--root "$d")
check "Intel Iris Xe + NVIDIA (hybrid)" \
    '.desktop == "card1" and .games == "card0" and .battery == true and .level == "complete" and (.gpus | length) == 2' \
    env

# 2. AMD Radeon Barcelo integrated only (ASUS Vivobook M3504YA)
d=$work/barcelo
proc_base "$d" 15300 12
battery "$d"
write "$d/sys/class/drm/card0/device/vendor" "0x1002\n"
write "$d/sys/class/drm/card0/device/device" "0x15e7\n"
write "$d/sys/class/drm/card0/device/boot_vga" "1\n"
write "$d/sys/class/drm/card0/device/mem_info_vram_total" "536870912\n"
write "$d/sys/class/drm/card0/device/uevent" "DRIVER=amdgpu\nPCI_SLOT_NAME=0000:04:00.0\n"
EXTRA_ARGS=(--root "$d")
check "AMD Barcelo only (Vivobook M3504YA, 16 GB)" \
    '.gpus[0].family == "integrated" and .gpus[0].manufacturer == "amd" and .desktop == "card0" and .games == "card0" and .level == "complete"' \
    env

# 3. Desktop with dedicated + integrated AMD
d=$work/tower-amd
proc_base "$d" 32000 16
write "$d/sys/class/drm/card0/device/vendor" "0x1002\n"
write "$d/sys/class/drm/card0/device/device" "0x747e\n"
write "$d/sys/class/drm/card0/device/boot_vga" "1\n"
write "$d/sys/class/drm/card0/device/mem_info_vram_total" "17179869184\n"
write "$d/sys/class/drm/card0/device/uevent" "DRIVER=amdgpu\nPCI_SLOT_NAME=0000:03:00.0\n"
write "$d/sys/class/drm/card1/device/vendor" "0x1002\n"
write "$d/sys/class/drm/card1/device/device" "0x164e\n"
write "$d/sys/class/drm/card1/device/boot_vga" "0\n"
write "$d/sys/class/drm/card1/device/mem_info_vram_total" "536870912\n"
write "$d/sys/class/drm/card1/device/uevent" "DRIVER=amdgpu\nPCI_SLOT_NAME=0000:0e:00.0\n"
EXTRA_ARGS=(--root "$d")
check "Torre AMD dedicada + integrada" \
    '.battery == false and .gpus[0].family == "dedicated" and .gpus[1].family == "integrated" and .desktop == "card0" and .games == "card0" and .level == "complete"' \
    env

# 4. Intel only (8 GB -> balanced)
d=$work/intel
proc_base "$d" 8192 8
battery "$d"
write "$d/sys/class/drm/card0/device/vendor" "0x8086\n"
write "$d/sys/class/drm/card0/device/device" "0x9a49\n"
write "$d/sys/class/drm/card0/device/boot_vga" "1\n"
write "$d/sys/class/drm/card0/device/uevent" "DRIVER=i915\nPCI_SLOT_NAME=0000:00:02.0\n"
EXTRA_ARGS=(--root "$d")
check "Intel integrated only (8 GB)" \
    '.gpus[0].family == "integrated" and .desktop == "card0" and .games == "card0" and .level == "balanced"' \
    env

# 5. Intel Arc dedicada
d=$work/arc
proc_base "$d" 16384 8
write "$d/sys/class/drm/card0/device/vendor" "0x8086\n"
write "$d/sys/class/drm/card0/device/device" "0x56a0\n"
write "$d/sys/class/drm/card0/device/boot_vga" "1\n"
write "$d/sys/class/drm/card0/device/uevent" "DRIVER=xe\nPCI_SLOT_NAME=0000:03:00.0\n"
EXTRA_ARGS=(--root "$d")
check "Intel Arc dedicada" \
    '.gpus[0].manufacturer == "intel" and .gpus[0].family == "dedicated" and .desktop == "card0" and .games == "card0" and .level == "complete"' \
    env

# 6. Virtual machine (virtio / simpledrm)
d=$work/vm
proc_base "$d" 8192 4
write "$d/sys/class/drm/card0/device/vendor" "0x1af4\n"
write "$d/sys/class/drm/card0/device/uevent" "DRIVER=virtio_gpu\n"
EXTRA_ARGS=(--root "$d")
check "Virtual machine (virtio_gpu)" \
    '.gpus[0].family == "virtual" and .desktop == null and .games == null and .level == "light"' \
    env

# 7. No GPU
d=$work/vacio
mkdir -p "$d"
EXTRA_ARGS=(--root "$d")
check "No GPU or /proc" \
    '(.gpus | length) == 0 and .desktop == null and .games == null and .level == "light"' \
    env

# 8. LIBGL_ALWAYS_SOFTWARE=1 and user overrides
EXTRA_ARGS=(--root "$work/hibrido")
check "LIBGL_ALWAYS_SOFTWARE=1 fuerza ligero" \
    '.level == "light"' \
    env LIBGL_ALWAYS_SOFTWARE=1

state=$work/state
write "$state/nakar/level" "balanced\n"
check "Archivo XDG_STATE_HOME/nakar/level manda" \
    '.level == "balanced"' \
    env XDG_STATE_HOME="$state" LIBGL_ALWAYS_SOFTWARE=1

check "NAKAR_LEVEL overrides the file" \
    '.level == "light"' \
    env XDG_STATE_HOME="$state" NAKAR_LEVEL=light

# 9. Real machine (sanity check)
EXTRA_ARGS=()
check "Detection on the real computer" \
    '(.ram_mb > 0) and (.cores > 0) and (.level == "complete" or .level == "balanced" or .level == "light")' \
    env

exit "$failures"
