# What one model of computer needs and the kernel does not bring. Everybody carries it, and nothing of it starts on any other computer.
{ config, lib, pkgs, ... }:
let
  pad = "i2c-ASUP1303:00";
  again = "/sys/bus/i2c/drivers/nakar-touchpad";
in {
  # The touchpad of the ASUS Vivobook M3504YA hangs with the kernel's driver: drivers/touchpad
  boot.extraModulePackages = [ (config.boot.kernelPackages.callPackage ./touchpad.nix { }) ];
  # Before the rule that looks for a driver for each new thing (80-drivers). It is announced twice: by the board, and by the bus it hangs from
  services.udev.packages = [ (pkgs.writeTextDir "lib/udev/rules.d/60-nakar-touchpad.rules" ''
    ACTION=="add", SUBSYSTEM=="acpi|i2c", KERNEL=="ASUP1303:*|${pad}", RUN{builtin}+="kmod load nakar-touchpad"
  '') ];
  # Back from sleep it may not answer: it is started from the beginning
  systemd.services.nakar-touchpad = {
    description = "Wake the touchpad";
    wantedBy = [ "sleep.target" ];
    after = [ "systemd-suspend.service" "systemd-hibernate.service" "systemd-hybrid-sleep.service" "systemd-suspend-then-hibernate.service" ];
    unitConfig.ConditionPathExists = "${again}/${pad}";
    serviceConfig.Type = "oneshot";
    script = "sleep 2; echo ${pad} >${again}/unbind; echo ${pad} >${again}/bind";
  };
}
