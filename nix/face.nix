# The theme's drawing of the lock, also for signing in (rust/desktop/src/face.rs). There is no rule that lets it through: it always asks for an
# administrator's password.
{ pkgs, ... }:
let nakar = pkgs.callPackage ./nakar.nix { };
in {
  systemd.tmpfiles.rules = [ "d /var/lib/nakar/faces 0755 root root -" ];
  systemd.services."nakar-face@" = {
    description = "Keep the sign-in screen of the theme of %i";
    serviceConfig = {
      Type = "oneshot"; ExecStart = "${nakar}/bin/nakar desktop login-face keep %i"; TimeoutStartSec = "1min";
      StateDirectory = "nakar/faces"; StateDirectoryMode = "0755"; UMask = "0022"; MemoryMax = "400M";
      CapabilityBoundingSet = "CAP_DAC_READ_SEARCH"; NoNewPrivileges = true; ProtectSystem = "strict"; ProtectHome = "read-only"; PrivateNetwork = true;
      PrivateTmp = true; PrivateDevices = true; ProtectKernelTunables = true; ProtectKernelModules = true; ProtectControlGroups = true; ProtectClock = true;
      RestrictAddressFamilies = "none"; RestrictNamespaces = true; LockPersonality = true; SystemCallArchitectures = "native"; SystemCallFilter = [ "@system-service" "~@privileged" ];
    };
  };
}
