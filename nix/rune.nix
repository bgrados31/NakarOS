# All 16 NakarOS desktop apps drawn with Rune, linked against the Blood static library (nix/blood.nix).
{ lib, rustPlatform, callPackage, patchelf
, wayland, libxkbcommon, vulkan-loader, fontconfig, freetype, icu
, libheif, dav1d, libx11, libxcb, libpulseaudio, alsa-lib, gst_all_1, glib }:
let
  blood = callPackage ./blood.nix { };
  runtimeLibs = [
    wayland libxkbcommon vulkan-loader fontconfig.lib freetype icu
    libheif dav1d libx11 libxcb libpulseaudio alsa-lib
    gst_all_1.gstreamer.out gst_all_1.gst-plugins-base glib.out
  ];
in
rustPlatform.buildRustPackage {
  pname = "nakar-rune";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      (lib.fileset.difference ../rune (lib.fileset.maybeMissing ../rune/target))
      ../apps/installer/map/world.png
    ];
  };
  sourceRoot = "source/rune";
  cargoLock = {
    lockFile = ../rune/Cargo.lock;
    outputHashes = {
      "rune-0.0.1" = "sha256-LN/6z4qsPSpf8ljeZ6Xyad016c3EsadFtRdea+rpBW0=";
    };
  };
  nativeBuildInputs = [ patchelf ];
  env = {
    NAKAR_BLOOD_LIB = "${blood}/lib";
    # Linking 16 Rune windows with thin-LTO stalls rustc on small builders; -O3 + strip stays enabled.
    CARGO_PROFILE_RELEASE_LTO = "false";
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "16";
  };
  # Workspace [profile.release] uses panic = "abort", so Rust unit tests run in the quick profile (rune/t.sh).
  doCheck = false;
  postFixup = ''
    rpath="${lib.makeLibraryPath runtimeLibs}"
    patchelf --add-rpath "$rpath" "$out/bin/nakar-apps"
    for app in activity calculator capture clock documents files gallery installer music packages player settings store terminal themes welcome; do
      ln -s nakar-apps "$out/bin/nakar-$app-window"
    done
  '';
  meta.license = lib.licenses.gpl3Plus;
}
