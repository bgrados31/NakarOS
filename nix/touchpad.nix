# The driver in drivers/touchpad, for the kernel it is given. It takes the kernel's own i2c-hid as it is and builds around it.
# With a kernel where it no longer builds it comes out empty, with a warning: that touchpad goes back to the kernel's driver, and
# nobody is left without their update. `nix build .#probe-touchpad` says so before a version is published.
{ lib, stdenv, kernel, kernelModuleMakeFlags }:
stdenv.mkDerivation {
  pname = "nakar-touchpad"; version = "1-${kernel.version}";
  inherit (kernel) src;
  nativeBuildInputs = kernel.moduleBuildDependencies;
  hardeningDisable = [ "pic" ];
  # From the whole kernel, only its folder
  unpackPhase = ''
    runHook preUnpack
    mkdir it; tar xf $src --wildcards --strip-components=4 -C it '*/drivers/hid/i2c-hid/*'; tar xf $src --wildcards --strip-components=3 '*/drivers/hid/hid-ids.h'
    cp ${../drivers/touchpad/nakar-touchpad.c} it/pad.c
    echo 'obj-m := nakar-touchpad.o
    nakar-touchpad-y := pad.o i2c-hid-dmi-quirks.o' > it/Makefile
    runHook postUnpack
  '';
  makeFlags = kernelModuleMakeFlags ++ [ "-C" "${kernel.dev}/lib/modules/${kernel.modDirVersion}/build" "KERNELRELEASE=${kernel.modDirVersion}" "INSTALL_MOD_PATH=${placeholder "out"}" ];
  buildPhase = ''
    runHook preBuild
    make $makeFlags M=$PWD/it modules || rm -f it/*.ko
    runHook postBuild
  '';
  installPhase = ''
    runHook preInstall
    mkdir -p $out
    if [ -f it/nakar-touchpad.ko ]; then make $makeFlags M=$PWD/it modules_install
    else echo "✘ drivers/touchpad does not build with Linux ${kernel.version}: that touchpad will use the kernel's driver" >&2; fi
    runHook postInstall
  '';
  meta = { description = "Touchpad of the ASUS Vivobook M3504YA"; license = lib.licenses.gpl2Only; platforms = lib.platforms.linux; };
}
