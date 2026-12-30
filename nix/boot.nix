# Boot menu: NakarOS, other systems on the computer (Windows, another Linux), and previous generations.
# Uses GRUB instead of systemd-boot because it detects Windows even when it boots from another partition, which is typical in dual-boot setups.
{ config, lib, pkgs, ... }:
let
  cfg = config.boot.loader.grub;
  t = import ./words.nix { inherit config lib; };
  account = t "Opening your choice in %d s";
  help = t "Arrows to choose · Enter to open";
  previous = t "Earlier versions of NakarOS";
  plate = t "Firmware settings (UEFI)";
  theme = pkgs.callPackage ./menu.nix { inherit account help; };
  opening = pkgs.callPackage ./opening.nix { };
in {
  boot.loader = {
    timeout = lib.mkDefault 8;
    grub = {
      # Only when the computer already uses GRUB (set by the installer); otherwise changes nothing
      useOSProber = lib.mkDefault true;
      configurationLimit = lib.mkDefault 12;
      gfxmodeEfi = lib.mkDefault "auto";
      theme = lib.mkOverride 900 theme;
      # What is seen while the choice opens, instead of a black box over the menu
      splashImage = lib.mkOverride 900 "${theme}/opening.png";
      extraEntriesBeforeNixOS = false;
      extraEntries = lib.mkIf cfg.efiSupport ''
        menuentry "${plate}" --class firmware { fwsetup }
      '';
      # Names as a person would say them, with other systems ahead of things rarely opened.
      # If nothing else boots on this computer, do not make the user wait.
      extraInstallCommands = ''
        ${pkgs.gawk}/bin/awk -f ${../brand/menu/sort.awk} -v previous=${lib.escapeShellArg previous} -v delay=${toString config.boot.loader.timeout} /boot/grub/grub.cfg >/boot/grub/grub.cfg.fresh &&
          ${pkgs.grub2}/bin/grub-script-check /boot/grub/grub.cfg.fresh && mv /boot/grub/grub.cfg.fresh /boot/grub/grub.cfg
        # and that picture with the shape of the screen: the computer's own, or else the first one connected
        shape=$(for s in /sys/class/drm/card*-eDP-* /sys/class/drm/card*-*; do
          [ "$(cat "$s/status" 2>/dev/null)" = connected ] && head -n 1 "$s/modes" && break
        done | ${pkgs.gawk}/bin/awk -F '[xi]' '$2 > 0 { was = 9; n = split("125 133 150 160 178 237 356", all, " "); for (i = 1; i <= n; i++) { d = log($1 / $2 * 100 / all[i]); d = d < 0 ? -d : d; if (d < was) { was = d; best = all[i] } } print best }') || true
        if [ -n "$shape" ] && [ -e /boot/background.png ]; then cp "${opening}/$shape.png" /boot/background.png || true; fi
        # Keep a backup of NakarOS's default opening screen so themes can replace /boot/background.png and restore it cleanly
        if [ -e /boot/background.png ]; then cp -f /boot/background.png /boot/background.nakar.png || true; fi
        if [ -e /var/lib/nakar/screens/opening.png ] && [ -e /boot/background.png ]; then cp -f /var/lib/nakar/screens/opening.png /boot/background.png || true; fi
      '' + lib.optionalString cfg.efiSupport ''
        # Some computers lose the list of what they can start, and then only look for this file: ours goes there when there is none, and it is kept
        # up to date. That of Windows or another system is not touched: `spare` says which one we left
        ( cd ${lib.escapeShellArg config.boot.loader.efi.efiSysMountPoint}/EFI
          own=$(ls -t NakarOS*/grubx64.efi | head -n 1); sum() { sha256sum "$1" | cut -d ' ' -f 1; }
          spare=''${own%/*}/spare
          if [ -n "$own" ] && { [ ! -e BOOT/BOOTX64.EFI ] || [ "$(cat "$spare" 2>/dev/null)" = "$(sum BOOT/BOOTX64.EFI)" ]; }; then
            mkdir -p BOOT && cp "$own" BOOT/BOOTX64.NEW && mv BOOT/BOOTX64.NEW BOOT/BOOTX64.EFI && sum BOOT/BOOTX64.EFI >"$spare"
          fi ) || true
      '';
    };
  };
}
