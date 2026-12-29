# The fingerprint reader: it unlocks the screen, gives permission in our window, and serves for `sudo`. It costs nothing on a computer without one:
# the service only starts when somebody asks for it. When signing in after turning on, the password is always asked for, as it opens the keyring.
#
# Whoever has taught a finger is asked for it first, and can go to the password at any moment: in our window, by writing; in a terminal, with Enter.
# pam_fprintd cannot be told to stop, and leaves whoever wants to write waiting; that is why here it is fprintd's own order that reads the finger.
{ config, lib, pkgs, ... }:
let
  t = import ./words.nix { inherit config lib; };
  wait = lib.escapeShellArg (t "Put your finger on the reader, or press Enter to write the password");
  unknown = lib.escapeShellArg (t "That finger was not recognized");
  # Success, only if the reader says that the finger is of that person. Anything else ends, and the password is asked for
  first = pkgs.writeShellScript "nakar-finger" ''
    PATH=${lib.makeBinPath [ pkgs.coreutils pkgs.gnugrep pkgs.systemd config.services.fprintd.package ]}
    [ "$PAM_TYPE" = auth ] && [ -n "$PAM_USER" ] && [ -z "$PAM_RHOST" ] || exit 1
    # From another computer nobody can touch the reader
    read -r session 2>/dev/null </proc/self/sessionid && [ "$(loginctl show-session "$session" -P Remote 2>/dev/null)" = yes ] && exit 1
    LC_ALL=C timeout 5 fprintd-list "$PAM_USER" 2>/dev/null | grep -q '^ - #' || exit 1
    window= ; [ "$PAM_SERVICE" != polkit-1 ] || window=1
    says() { if [ $window ]; then echo "nakar:$1"; else echo "$2"; fi; }
    # Our window asks to stop by touching this file (base/PasswordSlot.qml)
    stop=/run/nakar-finger/$PAM_USER; since=$(mktemp) || exit 1
    p= ; was=
    ends() { [ -z "$p" ] || { kill "$p"; wait "$p"; } 2>/dev/null; [ -z "$was" ] || stty "$was" <&3; rm -f "$since"; }
    trap ends EXIT; trap 'exit 1' HUP INT TERM
    # In a terminal, what is written meanwhile is not shown. PAM runs this apart from the terminal, so it is opened by its name; if Enter could not
    # be heard, the password is asked for at once
    if [ ! $window ]; then
      { exec 3<>"/dev/''${PAM_TTY#/dev/}"; } 2>/dev/null && was=$(stty -g <&3 2>/dev/null) && stty -echo <&3 || { was=; exit 1; }
    fi
    says ready ${wait}
    end=$((SECONDS + 30))
    for try in 1 2 3; do
      fprintd-verify "$PAM_USER" >/dev/null 2>&1 & p=$!
      while kill -0 "$p" 2>/dev/null; do
        [ $SECONDS -lt $end ] && [ ! "$stop" -nt "$since" ] || exit 1
        if [ -n "$was" ]; then read -r -t .1 -u 3 && exit 1; else sleep .1; fi
      done
      if wait "$p"; then p=; exit 0; fi
      p=; [ $try = 3 ] || says unknown ${unknown}
    done
    exit 1
  '';
  before = name: { nakar-finger = { order = config.security.pam.services.${name}.rules.auth.unix.order - 10; control = "sufficient"; modulePath = "${config.security.pam.package}/lib/security/pam_exec.so"; args = [ "quiet" "stdout" "${first}" ]; }; };
in {
  services.fprintd = { enable = lib.mkDefault true; enablePam = lib.mkDefault false; };
  security.pam.services = lib.mkIf config.services.fprintd.enable { polkit-1.rules.auth = before "polkit-1"; sudo.rules.auth = before "sudo"; };
  systemd.tmpfiles.rules = [ "d /run/nakar-finger 1777 root root -" ];
  # The readers that nobody has a free driver for yet, by their number: Settings says so instead of saying that there is none
  environment.etc."nakar/finger-unsupported" = lib.mkIf config.services.fprintd.enable { source = pkgs.runCommandLocal "nakar-finger-unsupported" { } ''
    sed -n '/^# Known unsupported/,$ s/^usb:v\(....\)p\(....\).*/\1:\2/p' ${pkgs.libfprint}/lib/udev/hwdb.d/*.hwdb | tr A-F a-f >$out; [ -s $out ]
  ''; };
}
