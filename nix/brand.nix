# Name, boot, and wallpapers of NakarOS.
{ config, pkgs, lib, ... }:
let
  t = import ./words.nix { inherit config lib; };
  # Apart from the texts: the same ones in every language, so the installer already has them made
  drawings = pkgs.runCommand "nakaros-boot-drawings" { nativeBuildInputs = [ pkgs.librsvg ]; } ''
    mkdir $out
    rsvg-convert -w 512 ${../brand/symbol-nacre.svg} -o $out/symbol.png
    for f in lighting field; do rsvg-convert ${../brand/boot}/$f.svg -o $out/$f.png; done
  '';
  boot = pkgs.runCommand "nakaros-boot" { ask = t "Write your password to open the disk"; wrong = t "Incorrect password. Try again."; } ''
    d=$out/share/plymouth/themes/nakaros; mkdir -p $d
    cp ${drawings}/*.png $d
    substitute ${../brand/boot/nakaros.script} $d/nakaros.script --subst-var ask --subst-var wrong
    substitute ${../brand/boot/nakaros.plymouth} $d/nakaros.plymouth --replace-fail @out@ $out
  '';
  wallpapers = pkgs.runCommand "nakaros-wallpapers" { } ''
    for f in ${../brand/wallpapers}/*.jpg; do
      n=$(basename $f .jpg); d=$out/share/wallpapers/$n; mkdir -p $d/contents/images
      cp $f $d/contents/images/3840x2400.jpg
      echo "{\"KPlugin\":{\"Id\":\"$n\",\"Name\":\"$n\",\"License\":\"CC-BY-SA-4.0\"}}" > $d/metadata.json
    done
  '';
  fonts = pkgs.runCommand "nakaros-fonts" { } ''
    install -Dm644 -t $out/share/fonts/truetype ${../themes/tide/fonts}/*.ttf
  '';
in {
  system.nixos.distroName = lib.mkDefault "NakarOS";
  boot.plymouth = { enable = lib.mkDefault true; theme = lib.mkDefault "nakaros"; themePackages = [ boot ]; font = lib.mkDefault "${fonts}/share/fonts/truetype/Figtree-Medium.ttf"; };
  # From the menu to the boot screen without a wall of text or blinking cursor: it only shows up if something goes wrong
  boot.kernelParams = [ "quiet" "udev.log_level=3" "systemd.show_status=auto" "vt.global_cursor_default=0" ];
  boot.consoleLogLevel = lib.mkDefault 3;
  environment.systemPackages = [ wallpapers ];
  fonts.packages = [ fonts ];
}
