# The driver of drivers/touchpad in four made-up computers: that model with a touchpad that answers (fake-pad.c), with one that does not,
# the touchpad in another model, and one with neither. How the finger feels can only be known on the real one.
# nix build .#probe-touchpad
{ lib, testers, runCommand, acpica-tools, evtest, linuxPackages_latest }:
let
  table = file: runCommand "pad.aml" { nativeBuildInputs = [ acpica-tools ]; } "iasl -p $out ${file}; [ -f $out ] || mv $out.aml $out";
  fake = { stdenv, kernel, kernelModuleMakeFlags }: stdenv.mkDerivation {
    name = "fake-pad"; dontUnpack = true; hardeningDisable = [ "pic" ];
    nativeBuildInputs = kernel.moduleBuildDependencies;
    makeFlags = kernelModuleMakeFlags ++ [ "-C" "${kernel.dev}/lib/modules/${kernel.modDirVersion}/build" "INSTALL_MOD_PATH=${placeholder "out"}" ];
    buildPhase = "mkdir it; cp ${./fake-pad.c} it/fake-pad.c; echo 'obj-m := fake-pad.o' >it/Makefile; make $makeFlags M=$PWD/it modules";
    installPhase = "make $makeFlags M=$PWD/it modules_install";
  };
  computer = board: pad: { config, ... }: {
    imports = [ ../../nix/computers.nix ];
    virtualisation.memorySize = 700;
    virtualisation.qemu.options = [ "-machine q35" "-smbios type=1,manufacturer=\"ASUSTeK COMPUTER INC.\"" "-smbios type=2,manufacturer=\"ASUSTeK COMPUTER INC.\",product=${board}" ] ++ lib.optional (pad != null) "-acpitable file=${table pad}";
    boot.kernelModules = [ "i2c_i801" ];
    boot.kernelPackages = linuxPackages_latest;
    boot.extraModulePackages = [ (config.boot.kernelPackages.callPackage fake { }) ];
    environment.systemPackages = [ evtest ];
  };
in testers.runNixOSTest {
  name = "nakaros-touchpad";
  nodes = { real = computer "M3504YA" ./loose-pad.asl; itself = computer "M3504YA" ./pad.asl; cousin = computer "X515JA" ./pad.asl; other = computer "X515JA" null; };
  testScript = builtins.readFile ./touchpad.py;
}
