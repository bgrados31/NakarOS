# What the person can change in Settings without building the system again: the time zone and the name of the computer.
# The configuration (what was chosen when installing) says how they start; from then on, /etc keeps what the person wants.
{ config, lib, ... }:
let zone = config.time.timeZone; name = config.networking.hostName;
in {
  environment.etc = lib.mkMerge [
    (lib.mkIf (zone != null) { localtime.enable = lib.mkForce false; })
    (lib.mkIf (name != "") { hostname.enable = lib.mkForce false; })
  ];
  systemd.services = {
    systemd-timedated.environment = lib.mkIf (zone != null) { SYSTEMD_ETC_LOCALTIME = lib.mkForce "/etc/localtime"; };
    systemd-hostnamed.environment.SYSTEMD_ETC_HOSTNAME = lib.mkForce "/etc/hostname";
  };
  system.activationScripts.person = lib.stringAfter [ "etc" ] ''
    ${lib.optionalString (zone != null) ''[ -L /etc/localtime ] || ln -sf ${lib.escapeShellArg "/etc/zoneinfo/${zone}"} /etc/localtime''}
    ${lib.optionalString (name != "") ''[ -s /etc/hostname ] || echo ${lib.escapeShellArg name} >/etc/hostname''}
  '';
  # Whoever runs the computer does not type the password for this. polkit speaks an old JavaScript: no `includes`
  security.polkit.extraConfig = ''
    polkit.addRule(function(action, who) {
      if (["org.freedesktop.timedate1.set-timezone", "org.freedesktop.hostname1.set-static-hostname", "org.freedesktop.hostname1.set-hostname"].indexOf(action.id) >= 0 &&
          who.local && who.active && who.isInGroup("wheel"))
        return polkit.Result.YES;
    });
  '';
}
