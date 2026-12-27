# System versions (rust/update). Once a day it looks for a new one, and says so: nothing is downloaded until the person
# asks for it, and it is applied on reboot. Settings starts these units and reads progress from /run/nakar/update.json.
{ config, lib, pkgs, ... }:
let
  nakar = pkgs.callPackage ./nakar.nix { };
  # What each version brought, newest first
  history = lib.sort (a: b: lib.versionOlder b.version a.version) (map (f: lib.importJSON (../releases + "/${f}")) (lib.filter (lib.hasSuffix ".json") (lib.attrNames (builtins.readDir ../releases))));
  service = description: order: {
    description = description;
    # Never on the installation disc: there is no system to update there
    unitConfig.ConditionPathExists = "/etc/nixos/configuration.nix";
    path = [ config.nix.package.out pkgs.gnutar pkgs.gzip pkgs.xz pkgs.gitMinimal pkgs.curl ];
    environment = { HOME = "/root"; inherit (config.environment.sessionVariables) NIX_PATH; };
    # Mid-upgrade, do not stop or repeat
    restartIfChanged = false;
    stopIfChanged = false;
    serviceConfig = {
      Type = "oneshot"; ExecStart = "${nakar}/bin/nakar update ${order}";
      RuntimeDirectory = "nakar"; RuntimeDirectoryPreserve = true; StateDirectory = "nakar";
      Nice = 15; IOSchedulingClass = "idle"; CPUWeight = 20; TimeoutStartSec = "6h";
    };
  };
  regular = when: { wantedBy = [ "timers.target" ]; timerConfig = { OnCalendar = when; Persistent = true; RandomizedDelaySec = "2h"; }; };
in {
  systemd.services = {
    nakar-look = lib.recursiveUpdate (service "Look for a new NakarOS version" "look") {
      after = [ "network-online.target" ]; wants = [ "network-online.target" ];
    };
    nakar-update = lib.recursiveUpdate (service "Prepare the new NakarOS version" "search") {
      after = [ "network-online.target" ]; wants = [ "network-online.target" ];
    };
    "nakar-version@" = service "Revert to version %i on reboot" "version %i";
    nakar-clean = service "Delete old NakarOS versions" "clean";
    # Adds or removes the NVIDIA driver (%i: nvidia or free), also for the next boot
    "nakar-graphics@" = service "Prepare the graphics driver" "graphics %i";
    # Installs or removes what is needed to create themes and programs (nix/create.nix)
    "nakar-create@" = service "Prepare the creation tools" "create %i";
  };
  systemd.timers = { nakar-look = regular "daily"; nakar-clean = regular "weekly"; };
  environment.etc = {
    "nakar/version".text = lib.fileContents ../VERSION + "\n";
    "nakar/releases.json".text = builtins.toJSON history;
  };
  # Between cleanings: if a download or a build leaves less than 5 GB, what nobody uses goes at that moment, until there are 15.
  # The versions one can go back to are never touched here
  nix.settings = { min-free = lib.mkDefault (5 * 1024 * 1024 * 1024); max-free = lib.mkDefault (15 * 1024 * 1024 * 1024); };
  # The last known state persists across reboots
  systemd.tmpfiles.rules = [ "d /run/nakar 0755 root root -" "C /run/nakar/update.json 0644 root root - /var/lib/nakar/update.json" ];
  boot.loader.systemd-boot.configurationLimit = lib.mkDefault 12;
  # Preparing a version changes nothing until reboot: admins do not have to enter their password
  security.polkit.extraConfig = ''
    polkit.addRule(function(action, who) {
      if (action.id == "org.freedesktop.systemd1.manage-units" && ["nakar-look.service", "nakar-update.service"].indexOf(action.lookup("unit")) >= 0 &&
          action.lookup("verb") == "start" && who.local && who.active && who.isInGroup("wheel"))
        return polkit.Result.YES;
    });
  '';
}
