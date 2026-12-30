# The fingerprint reader: it unlocks the screen, signs in at startup, gives permission in our window, and serves for `sudo`. It costs nothing on a
# computer without one: the service only starts when somebody asks for it.
#
# Whoever has taught a finger is asked for it first, and can go to the password at any moment: in our window, by writing; in a terminal, with Enter.
# pam_fprintd cannot be told to stop, and leaves whoever wants to write waiting; that is why here it is fprintd's own order that reads the finger.
{ config, lib, pkgs, ... }:
let
  t = import ./words.nix { inherit config lib; };
  wait = lib.escapeShellArg (t "Put your finger on the reader, or press Enter to write the password");
  touch = lib.escapeShellArg (t "Put your finger on the reader");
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
  # First-boot sign-in (SDDM): runs after pam_unix fails. If a non-empty password was typed, fail immediately so wrong passwords never hang;
  # if an empty password was submitted (Enter or the fingerprint button) and the user has enrolled fingers, read the finger instead.
  firstLogin = pkgs.writeShellScript "nakar-finger-sddm" ''
    PATH=${lib.makeBinPath [ pkgs.coreutils pkgs.gnugrep config.services.fprintd.package ]}
    [ "$PAM_TYPE" = auth ] && [ -n "$PAM_USER" ] && [ -z "$PAM_RHOST" ] || exit 1
    IFS= read -r -d "" tok || true
    [ -z "$tok" ] || exit 1
    LC_ALL=C timeout 5 fprintd-list "$PAM_USER" 2>/dev/null | grep -q '^ - #' || exit 1
    p=
    ends() { [ -z "$p" ] || { kill "$p"; wait "$p"; } 2>/dev/null; }
    trap ends EXIT; trap 'exit 1' HUP INT TERM
    echo ${touch}
    end=$((SECONDS + 20))
    for try in 1 2 3; do
      fprintd-verify "$PAM_USER" >/dev/null 2>&1 & p=$!
      while kill -0 "$p" 2>/dev/null; do
        [ $SECONDS -lt $end ] || exit 1
        sleep .1
      done
      if wait "$p"; then p=; exit 0; fi
      p=; [ $try = 3 ] || echo ${unknown}
    done
    exit 1
  '';
  before = name: { nakar-finger = { order = config.security.pam.services.${name}.rules.auth.unix.order - 10; control = "sufficient"; modulePath = "${config.security.pam.package}/lib/security/pam_exec.so"; args = [ "quiet" "stdout" "${first}" ]; }; };
  pamUnix = config.security.pam.pam_unixModulePath;
in {
  services.fprintd = { enable = lib.mkDefault true; enablePam = lib.mkDefault false; };
  security.pam.services = lib.mkIf config.services.fprintd.enable {
    polkit-1.rules.auth = before "polkit-1";
    sudo.rules.auth = before "sudo";
    # kscreenlocker runs `kde-fingerprint` as a non-interactive authenticator alongside `kde`. Including pam_unix here would emit a password prompt
    # whenever pam_fprintd times out or fails, causing kscreenlocker to disable the fingerprint worker for the rest of the lock session.
    kde-fingerprint.unixAuth = lib.mkForce false;
    # Password login runs first (unlocking KWallet with 0 delay); empty password falls through to the fingerprint reader.
    sddm.rules.auth = lib.mkForce {
      unix-early = { order = 11700; control = "optional"; modulePath = pamUnix; args = [ "likeauth" "nullok" ]; };
      kwallet = { order = 12100; control = "optional"; modulePath = "${pkgs.kdePackages.kwallet-pam}/lib/security/pam_kwallet5.so"; };
      unix = { order = 13100; control = "sufficient"; modulePath = pamUnix; args = [ "likeauth" "nullok" "try_first_pass" ]; };
      nakar-finger = { order = 13500; control = "sufficient"; modulePath = "${config.security.pam.package}/lib/security/pam_exec.so"; args = [ "expose_authtok" "quiet" "stdout" "${firstLogin}" ]; };
      deny = { order = 13900; control = "required"; modulePath = "${config.security.pam.package}/lib/security/pam_deny.so"; };
    };
  };
  # USB fingerprint sensors often reset during suspend; restart fprintd if it was active so the lock screen gets a fresh handle on resume.
  systemd.services.nakar-finger-resume = lib.mkIf config.services.fprintd.enable {
    description = "Refresh fingerprint reader after resume";
    after = [ "suspend.target" "hibernate.target" "hybrid-sleep.target" "suspend-then-hibernate.target" ];
    wantedBy = [ "suspend.target" "hibernate.target" "hybrid-sleep.target" "suspend-then-hibernate.target" ];
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${pkgs.systemd}/bin/systemctl try-restart fprintd.service";
    };
  };
  systemd.tmpfiles.rules = [ "d /run/nakar-finger 1777 root root -" ];
  # The readers that nobody has a free driver for yet, by their number: Settings says so instead of saying that there is none
  environment.etc."nakar/finger-unsupported" = lib.mkIf config.services.fprintd.enable { source = pkgs.runCommandLocal "nakar-finger-unsupported" { } ''
    sed -n '/^# Known unsupported/,$ s/^usb:v\(....\)p\(....\).*/\1:\2/p' ${pkgs.libfprint}/lib/udev/hwdb.d/*.hwdb | tr A-F a-f >$out; [ -s $out ]
  ''; };
}
