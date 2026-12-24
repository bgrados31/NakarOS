#!/usr/bin/env bash
set -euo pipefail
umask 077
mode=${1:?Missing live or disk}
dir=${2:?Missing probe directory}
case "$mode" in
    live)
        iso=$(realpath "${3:?Missing ISO file}")
        [[ -f "$iso" && "$iso" == *.iso && "$iso" != *,* ]]
        mkdir -m 700 -- "$dir"
        cp "$NAKAR_OVMF/FV/OVMF_VARS.fd" "$dir/vars.fd"
        chmod u+w "$dir/vars.fd"
        qemu-img create -f qcow2 "$dir/disk.qcow2" 48G
        boot=(-drive "file=$iso,media=cdrom,readonly=on,format=raw" -boot once=d)
        ;;
    disk) boot=() ;;
    *) exit 2 ;;
esac
cd -- "$dir"
for file in disk.qcow2 vars.fd; do [[ -f $file && ! -L $file ]]; done
exec qemu-system-x86_64 -name nakar-probe -machine q35,accel=kvm -cpu host -smp 4 -m 8192 \
    -drive "if=pflash,format=raw,readonly=on,file=$NAKAR_OVMF/FV/OVMF_CODE.fd" \
    -drive if=pflash,format=raw,file=vars.fd \
    -drive file=disk.qcow2,format=qcow2,if=virtio,discard=unmap \
    -device qemu-xhci -device usb-tablet -nic user,model=virtio-net-pci \
    -vga virtio -display "${NAKAR_VM_DISPLAY:-gtk}" -qmp unix:control.sock,server=on,wait=off \
    -serial file:serial.log -no-reboot "${boot[@]}"
