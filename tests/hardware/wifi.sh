#!/usr/bin/env bash
# Checks that the kernel and firmware NakarOS installs know the usual Wi-Fi cards: each one has a driver, and that driver
# has a firmware file for its family. It reads files; it does not touch the computer's own card.
# Usage: wifi.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
c='.#nixosConfigurations.standard.config'
modules=$(nix build --no-link --print-out-paths "$c.boot.kernelPackages.kernel.modules")
firmware=$(nix build --no-link --print-out-paths "$c.hardware.firmware")/lib/firmware
alias=$(echo "$modules"/lib/modules/*/modules.alias)
echo "  $(basename "$(dirname "$alias")")"
failures=0
# maker:card  a firmware file it asks for  name
while read -r id file name; do
    driver=$(awk -v m="pci:v0000${id%:*}d0000${id#*:}sv" 'index(toupper($2), toupper(m)) == 1 { print $3; exit }' "$alias")
    if [[ -z $driver ]]; then echo "✘ $name ($id): no driver knows it"; failures=1
    elif ! compgen -G "$firmware/$file*" >/dev/null; then echo "✘ $name ($id): $driver is missing $file"; failures=1
    else echo "✔ $name: $driver"; fi
done <<'L'
8086:2723 iwlwifi-cc-a0- Intel AX200
8086:51F1 iwlwifi-so-a0-gf-a0- Intel AX211
8086:272B iwlwifi-gl-c0-fm-c0- Intel BE200
14C3:7961 mediatek/WIFI_RAM_CODE_MT7961_1.bin MediaTek MT7921
14C3:7902 mediatek/WIFI_RAM_CODE_MT7902_1.bin MediaTek MT7902
14C3:0616 mediatek/WIFI_RAM_CODE_MT7922_1.bin MediaTek MT7922
14C3:7925 mediatek/mt7925/WIFI_RAM_CODE_MT7925_1_1.bin MediaTek MT7925
10EC:C821 rtw88/rtw8821c_fw.bin Realtek RTL8821CE
10EC:C822 rtw88/rtw8822c_fw.bin Realtek RTL8822CE
10EC:B851 rtw89/rtw8851b_fw Realtek RTL8851BE
10EC:8852 rtw89/rtw8852a_fw Realtek RTL8852AE
10EC:B852 rtw89/rtw8852b_fw Realtek RTL8852BE
10EC:8922 rtw89/rtw8922a_fw Realtek RTL8922AE
168C:003E ath10k/QCA6174/hw3.0/firmware- Qualcomm QCA6174
168C:0042 ath10k/QCA9377/hw1.0/firmware- Qualcomm QCA9377
17CB:1103 ath11k/WCN6855/hw2.0/amss.bin Qualcomm WCN6855
17CB:1107 ath12k/WCN7850/hw2.0/amss.bin Qualcomm WCN7850
L
exit $failures
