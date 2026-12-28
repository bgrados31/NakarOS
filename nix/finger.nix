# The fingerprint reader: it unlocks the screen, gives permission in our window, and serves for `sudo`. It costs nothing on a computer without one:
# the service only starts when somebody asks for it. When signing in after turning on, the password is always asked for, as it opens the keyring.
{ config, lib, pkgs, ... }:
let
  # Only with nothing written: a mistyped password says so at once, without waiting for a finger
  empty = pkgs.writeShellScript "nakar-nothing-written" ''IFS= read -r -d "" -n 1 c; [ -z "$c" ]'';
  # The password first, and then the finger. The usual order leaves whoever wants to write waiting for the reader to give up
  either = name: {
    fprintAuth = true;
    rules.auth = let unix = config.security.pam.services.${name}.rules.auth.unix.order; in {
      nakar-finger = { order = unix + 10; control = "[success=ignore default=die]"; modulePath = "${config.security.pam.package}/lib/security/pam_exec.so"; args = [ "quiet" "expose_authtok" "${empty}" ]; };
      fprintd = { order = lib.mkForce (unix + 20); settings = { max-tries = 3; timeout = 12; }; };
    };
  };
in {
  services.fprintd = { enable = lib.mkDefault true; enablePam = lib.mkDefault false; };
  security.pam.services = lib.mkIf config.services.fprintd.enable { polkit-1 = either "polkit-1"; sudo = either "sudo"; };
  # The readers that nobody has a free driver for yet, by their number: Settings says so instead of saying that there is none
  environment.etc."nakar/finger-unsupported" = lib.mkIf config.services.fprintd.enable { source = pkgs.runCommandLocal "nakar-finger-unsupported" { } ''
    sed -n '/^# Known unsupported/,$ s/^usb:v\(....\)p\(....\).*/\1:\2/p' ${pkgs.libfprint}/lib/udev/hwdb.d/*.hwdb | tr A-F a-f >$out; [ -s $out ]
  ''; };
}
