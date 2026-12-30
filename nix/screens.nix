# The screens of the theme when turning the computer on and off (rust/desktop/src/screens.rs). Plymouth draws them, from a folder that only root
# writes. Nothing goes into the startup files: until the disk is open the screen is ours, and if anything is missing it stays ours.
{ config, lib, pkgs, ... }:
let
  nakar = pkgs.callPackage ./nakar.nix { };
  plymouth = config.boot.plymouth.package;
  place = "/var/lib/nakar/screens";
  ours = config.environment.etc."plymouth/themes".source;
  # Ours, as Plymouth's own module writes it
  conf = pkgs.writeText "plymouthd.conf" "[Daemon]\nShowDelay=0\nDeviceTimeout=8\nTheme=${config.boot.plymouth.theme}\n";
  # A screen that lasts a little longer than the startup: the desktop waits for it, never more than four seconds
  wait = pkgs.writeShellScript "nakar-screen-wait" ''
    began=$(cat /run/nakar-screen 2>/dev/null) && hold=$(cat ${place}/hold 2>/dev/null) || exit 0
    [[ $began =~ ^[0-9.]+$ && $hold =~ ^[0-4](\.[0-9]+)?$ ]] || exit 0
    read -r now _ </proc/uptime
    left=$(${pkgs.gawk}/bin/awk "BEGIN { t = $hold - ($now - $began); print (t > 0 ? t : 0) }")
    exec ${pkgs.coreutils}/bin/sleep "$left"
  '';
in lib.mkIf config.boot.plymouth.enable {
  # Hold the initrd Nakar N splash briefly so a theme's own opening image + boot animation take over cleanly without flashing the N first.
  # Disk passphrase prompts still appear immediately; default NakarOS already shows its N via /boot/background.png.
  boot.plymouth.showDelay = lib.mkDefault 5;
  # Points to the theme's, when there is one; if the link leads nowhere, Plymouth reads the defaults: ours
  environment.etc."plymouth/plymouthd.conf".source = lib.mkForce (pkgs.runCommand "nakaros-plymouthd-conf" { } "ln -s ${place}/plymouthd.conf $out");
  environment.etc."plymouth/plymouthd.defaults".source = lib.mkForce conf;
  systemd.services = {
    # The person's desktop starts it after leaving the pictures in its runtime folder
    "nakar-screens@" = {
      description = "Keep the startup and shutdown screens of the theme of %i";
      environment = {
        NAKAR_BOOT_THEME = "${ours}/${config.boot.plymouth.theme}";
        NAKAR_GRUB_THEME = "${config.boot.loader.grub.theme}";
      };
      serviceConfig = {
        Type = "oneshot"; ExecStart = "${nakar}/bin/nakar desktop themes screens-keep %i"; TimeoutStartSec = "2min"; Nice = 10;
        StateDirectory = "nakar/screens"; StateDirectoryMode = "0755"; UMask = "0022"; MemoryMax = "700M";
        # Optional write access to /boot so the theme's opening image and GRUB bootloader theme stay in sync with moments.boot/menu
        ReadWritePaths = [ "-/boot" ];
        # It opens files that anyone could have written: outside its folder it can do nothing
        CapabilityBoundingSet = "CAP_DAC_READ_SEARCH"; NoNewPrivileges = true; ProtectSystem = "strict"; ProtectHome = "read-only"; PrivateNetwork = true;
        PrivateTmp = true; PrivateDevices = true; ProtectKernelTunables = true; ProtectKernelModules = true; ProtectControlGroups = true; ProtectClock = true;
        RestrictAddressFamilies = "none"; RestrictNamespaces = true; LockPersonality = true; SystemCallArchitectures = "native"; SystemCallFilter = [ "@system-service" "~@privileged" ];
      };
    };
    # Once the disk is open, the theme's takes over from ours
    nakar-screen = {
      description = "The startup screen of the theme";
      wantedBy = [ "sysinit.target" ]; before = [ "plymouth-quit.service" "display-manager.service" ]; after = [ "plymouth-start.service" "local-fs.target" "systemd-tmpfiles-setup.service" ];
      restartIfChanged = false; stopIfChanged = false;
      unitConfig = { DefaultDependencies = false; ConditionPathExists = [ "${place}/plymouthd.conf" "${place}/hold" ]; ConditionKernelCommandLine = "splash"; ConditionVirtualization = "!container"; RequiresMountsFor = place; IgnoreOnIsolate = true; };
      serviceConfig = {
        Type = "forking"; RemainAfterExit = true; KillMode = "mixed"; SendSIGKILL = false;
        ExecStartPre = [ "-${plymouth}/bin/plymouth quit --retain-splash" "-${plymouth}/bin/plymouth --wait" ];
        ExecStart = "${plymouth}/bin/plymouthd --mode=boot --pid-file=/run/plymouth/pid --attach-to-session";
        ExecStartPost = [ "-${plymouth}/bin/plymouth show-splash" "-${pkgs.runtimeShell} -c 'read -r now _ </proc/uptime; echo $now >/run/nakar-screen'" ];
      };
    };
    # Retain the final boot frame until SDDM draws its first frame (no black gap), and clear any stale shutdown frame from the previous session
    plymouth-quit.serviceConfig = {
      ExecStartPre = "-${wait}";
      ExecStart = lib.mkForce [ "" "-${plymouth}/bin/plymouth quit --retain-splash" ];
      ExecStartPost = "-${nakar}/bin/nakar desktop themes screens-clear-left";
    };
  };
  # Changes a picture and nothing else: whoever is in front of the computer and administers it does not have to write the password
  security.polkit.extraConfig = ''
    polkit.addRule(function(action, who) {
      if (action.id == "org.freedesktop.systemd1.manage-units" && action.lookup("unit") == "nakar-screens@" + who.user + ".service" &&
          action.lookup("verb") == "start" && who.local && who.active && who.isInGroup("wheel"))
        return polkit.Result.YES;
    });
  '';
}
