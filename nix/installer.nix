# The installation disc: NakarOS live, to try it out, with its own installer (apps/installer).
{ config, lib, pkgs, ... }:
let
  nakar = pkgs.callPackage ./nakar.nix { };
  sources = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../apps ../base ../lock ../components ../login ../language ../languages ../brand/boot ../brand/menu ../brand/wallpapers ../brand/icons ../brand/symbol-nacre.svg ../LICENSE ../VERSION ../releases
      ../themes/tide ../windows ../voice ../rust ../scripts/desktop-texts.py ../scripts/nakar-theme ../scripts/nakar-agents ../tests/base/rehearsal
      ../agents ../drivers ../docs/architecture.md ../docs/create-a-theme.md ../docs/create-an-app.md ../docs/design-rules.md ../docs/languages.md
      # All of this folder but the disc itself: a new file can't be forgotten
      (lib.fileset.difference (lib.fileset.fileFilter (f: f.hasExt "nix") ./.) ./installer.nix)
    ];
  };
  # The disc's own menu, in the disc's language
  spanish = lib.importJSON ../languages/es.json;
  menu = pkgs.callPackage ./menu.nix {
    account = spanish."Opening your choice in %d s";
    help = spanish."Arrows to choose · Enter to open";
  };
  # The countries by the name each of our languages gives them
  countries = pkgs.runCommand "nakaros-countries" { nativeBuildInputs = [ pkgs.python3 ]; } ''
    python3 - ${pkgs.isocodes}/share ${../languages} >$out <<'X'
    import gettext, json, pathlib, sys
    share, ours = map(pathlib.Path, sys.argv[1:])
    all = json.loads((share / "iso-codes/json/iso_3166-1.json").read_text())["3166-1"]
    def names(code):
        t = gettext.translation("iso_3166-1", share / "locale", [code.replace("-", "_")]).gettext
        return {c["alpha_2"]: t(c.get("common_name", c["name"])) for c in all}
    print(json.dumps({f.stem: names(f.stem) for f in ours.glob("*.json")}, ensure_ascii=False))
    X
  '';
  launcher = pkgs.runCommand "nakaros-installer" { nativeBuildInputs = [ pkgs.python3 ]; } ''
    install -Dm644 ${../installer/org.nakar.installer.desktop} $out/share/applications/org.nakar.installer.desktop
    python3 ${../scripts/desktop-texts.py} ${../languages} $out/share/applications/*.desktop
  '';
  # The disc writes its own grub.cfg, and after choosing it goes black twice: with a theme it has no picture for that moment, and each
  # entry leaves the graphics for the computer's text console. The picture is added and the entries stay in graphics, like the installed
  # system ("Text mode", with the T key, still has its console). It goes twice: in the disc's folder and in the partition that starts it
  picture = "sed -e '/^ *set theme=/a background_image --mode stretch (\$root)/EFI/BOOT/grub-theme/opening.png' -e '/# Fallback to UEFI console for boot/,+1d'";
  opening = c:
    if c.target == "/EFI" then c // { source = pkgs.runCommand "nakaros-efi" { } "cp -r --no-preserve=mode ${c.source} $out; ${picture} -i $out/BOOT/grub.cfg; grep -q opening.png $out/BOOT/grub.cfg"; }
    else if c.target == "/boot/efi.img" then c // { source = pkgs.runCommand "nakaros-efi.img" { nativeBuildInputs = [ pkgs.mtools ]; } ''
      cp --no-preserve=mode ${c.source} $out; mcopy -i $out ::/EFI/BOOT/grub.cfg old
      ${picture} old >grub.cfg; grep -q opening.png grub.cfg; touch --date=2000-01-01 grub.cfg; mcopy -o -m -i $out grub.cfg ::/EFI/BOOT/grub.cfg
    ''; }
    else c;
in {
  imports = [ ./nakaros.nix ];
  options.isoImage.contents = lib.mkOption { apply = map opening; };
  config = {
  isoImage = {
    squashfsCompression = "zstd -Xcompression-level 19";
    grubTheme = lib.mkForce menu;
    appendToMenuLabel = "";
  };
  # What the installer puts on the computer that the disc does not use: so it can also install offline
  system.extraDependencies = [ menu (pkgs.callPackage ./menu.nix { }) ] ++ (import ../installer/model.nix { inherit pkgs lib sources; }).parts;
  i18n.defaultLocale = "es_ES.UTF-8";
  services.xserver.xkb.layout = lib.mkDefault "es";
  # Logs straight into the desktop without a password, and without blanking the screen mid-install
  services.displayManager.autoLogin = { enable = true; user = "nixos"; };
  # The installer comes first here, and on its own; the welcome screen waits for the installed system
  systemd.user.services = {
    nakar-welcome.wantedBy = lib.mkForce [ ];
    nakar-installer = {
      description = "Install NakarOS";
      wantedBy = [ "graphical-session.target" ];
      partOf = [ "graphical-session.target" ];
      after = [ "graphical-session.target" "nakar-desktop.service" ];
      path = lib.mkForce [ ];
      serviceConfig = { ExecStartPre = "-${nakar}/bin/nakar desktop ready"; ExecStart = "${nakar}/bin/nakar app installer"; Slice = "app.slice"; };
    };
  };
  environment.etc."xdg/kscreenlockerrc".text = "[Daemon]\nAutolock=false\nLockOnResume=false\n";

  # What our installer works with: `nakar installer` (rust/installer)
  environment = {
    etc = {
      "nakar/sources".source = sources;
      "nakar/countries".source = countries;
      "nakar/locales".text = lib.concatStringsSep "\n" config.nakar.locales;
    };
    systemPackages = [ launcher ] ++ (with pkgs; [ ntfs3g cryptsetup dosfstools e2fsprogs efibootmgr util-linux curl ]);
  };
  # To move partitions by hand before installing
  programs.partition-manager.enable = true;
  # The installer runs as administrator with `pkexec`; on the disc nobody is asked for a password
  security.polkit.enablePkexecWrapper = true;
  };
}
