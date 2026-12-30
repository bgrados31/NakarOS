# The `nakar` program, apps, and shared parts, with everything they need to run.
{ lib, rustPlatform, runCommand, makeWrapper, pkg-config, desktop-file-utils, gst_all_1, pipewire, quickshell, qt6, kdePackages
, ffmpeg, curl, yt-dlp, iproute2, wl-clipboard, libjpeg_turbo, satty
, glib, glib-networking, libarchive, _7zz, libgsf, udisks, util-linux, pam, zstd, libxkbcommon, pdfium, qpdf, squashfsTools, pulseaudio, cups, python3, callPackage, jq, gawk, dbus, blesh }:
let
  language = callPackage ./language.nix { };
  windows = callPackage ./windows.nix { };
  voice = callPackage ./voice.nix { };
  reader = callPackage ./reader.nix { };
  terminal = callPackage ./terminal.nix { };
  rune = callPackage ./rune.nix { };
  guide = [ ../docs/architecture.md ../docs/create-a-theme.md ../docs/create-an-app.md ../docs/design-rules.md ../docs/languages.md ];
  program = rustPlatform.buildRustPackage {
    pname = "nakar-program";
    version = "0.1.0";
    src = lib.cleanSourceWith {
      src = ../rust;
      filter = path: _: baseNameOf path != "target";
    };
    cargoLock.lockFile = ../rust/Cargo.lock;
    nativeBuildInputs = [ pkg-config ];
    buildInputs = [ gst_all_1.gstreamer glib libarchive zstd libxkbcommon ];
    # To verify the current password when changing it
    env.NAKAR_LIBPAM = "${lib.getLib pam}/lib/libpam.so.0";
    # To open and render PDFs in Documents
    env.NAKAR_PDFIUM = "${lib.getLib pdfium}/lib/libpdfium.so";
    # Nako's ears and voice. What they know (the models) is not included here: downloaded if the user wants
    env.NAKAR_VOICE = "${voice}/lib/libnakar-voice.so";
    # Avoid thin-LTO stalls on small builders; -O3 + strip stays enabled and unit tests run via `cargo test`.
    env.CARGO_PROFILE_RELEASE_LTO = "false";
    doCheck = false;
  };
  qt = [ qt6.qtmultimedia qt6.qtdeclarative qt6.qtsvg qt6.qtimageformats kdePackages.kimageformats kdePackages.kirigami.unwrapped kdePackages.kpipewire terminal ];      # unwrapped: the other one only adds 120 MB of headers
in
runCommand "nakar-${lib.fileContents ../VERSION}" { nativeBuildInputs = [ makeWrapper desktop-file-utils python3 ]; meta.mainProgram = "nakar"; } ''
  mkdir -p "$out/share/nakar" "$out/share/applications"
  cp -r ${../apps} "$out/share/nakar/apps"
  cp -r ${../components} "$out/share/nakar/components"
  cp -r ${../languages} "$out/share/nakar/languages"
  # The desktop and its default theme: apps take colors from it when none is chosen
  cp -r ${../base} "$out/share/nakar/base"
  mkdir "$out/share/nakar/themes"; cp -r ${../themes/tide} "$out/share/nakar/themes/tide"
  # `nakar theme` and `nakar agents`, with the mock machine where themes are tested and the guide for agents
  install -Dm755 -t "$out/share/nakar/utilities" ${../scripts/nakar-theme} ${../scripts/nakar-agents}
  for f in "$out"/share/nakar/utilities/*; do mv "$f" "''${f%/*}/nakar-''${f##*nakar-}"; done
  cp ${../tests/base/rehearsal/System.qml} "$out/share/nakar/utilities/System.qml"
  mkdir -p "$out/share/nakar/agents/nakaros/references"; cp ${../agents/nakaros/SKILL.md} "$out/share/nakar/agents/nakaros/SKILL.md"
  ${lib.concatMapStringsSep "\n  " (f: ''cp ${f} "$out/share/nakar/agents/nakaros/references/${baseNameOf f}"'') guide}
  cp --no-preserve=mode ${../apps}/*/*.desktop "$out/share/applications/"
  python3 ${../scripts/desktop-texts.py} ${../languages} "$out"/share/applications/*.desktop
  # The lock screens to choose from, beside the one that draws them
  mkdir "$out/share/nakar/lock"; cp -r ${../lock/styles} "$out/share/nakar/lock/styles"
  mkdir -p "$out/share/plasma/shells"
  cp -r ${../lock/org.nakar.lock} "$out/share/plasma/shells/org.nakar.lock"
  chmod -R u+w "$out/share/plasma/shells/org.nakar.lock"
  mkdir -p "$out/share/plasma/shells/org.nakar.lock/contents/lockscreen/fonts"
  for l in Regular Bold; do cp "$out/share/nakar/themes/tide/fonts/Figtree-$l.ttf" "$out/share/plasma/shells/org.nakar.lock/contents/lockscreen/fonts/"; done
  # KWin permission so `nakar` can request screenshots and thumbnails via ScreenShot2 without disabling checks
  cat >"$out/share/applications/org.nakar.nakar.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=NakarOS
Exec=${program}/bin/nakar
NoDisplay=true
X-KDE-DBUS-Restricted-Interfaces=org.kde.KWin.ScreenShot2
EOF
  # Messages in a bottle arriving as files: MIME type, icon, and handler to open them on the desktop
  cp --no-preserve=mode ${../base/nakar-bottle.desktop} "$out/share/applications/org.nakar.bottle.desktop"
  python3 ${../scripts/desktop-texts.py} ${../languages} "$out/share/applications/org.nakar.bottle.desktop"
  install -Dm644 ${../base/nakar-bottle.xml} "$out/share/mime/packages/nakar-bottle.xml"
  install -Dm644 ${../base/nakar-theme.xml} "$out/share/mime/packages/nakar-theme.xml"
  install -Dm644 ${../brand/icons/bottle.png} "$out/share/icons/hicolor/256x256/mimetypes/application-x-nakar-bottle.png"
  install -Dm644 ${../brand/icons/nako.png} "$out/share/icons/hicolor/256x256/apps/org.nakar.nako.png"
  # Theme colors for KDE apps, and window styling for GTK apps
  mkdir "$out/share/color-schemes"; cp ${../themes/tide/schemes}/*.colors "$out/share/color-schemes/"
  # The terminal, by the names other programs look for
  mkdir -p "$out/bin"
  printf '#!/bin/sh\nexec %s terminal "$@"\n' "$out/bin/nakar" >"$out/bin/nakar-terminal"
  printf '#!/bin/sh\n[ $# = 0 ] && exec %s terminal\nexec %s terminal -e "$@"\n' "$out/bin/nakar" "$out/bin/nakar" >"$out/bin/xdg-terminal-exec"
  chmod +x "$out"/bin/*
  cp -r ${../windows/gtk} "$out/share/nakar/gtk"
  mkdir "$out/share/konsole"; cp ${../windows/terminal}/* "$out/share/konsole/"
  mkdir -p "$out/share/plasma/look-and-feel"; cp -r ${../windows/look} "$out/share/plasma/look-and-feel/org.nakar.look"
  mkdir "$out/share/kglobalaccel"; cp --no-preserve=mode ${../base}/nakar-shortcuts.desktop "$out/share/kglobalaccel/"
  python3 ${../scripts/desktop-texts.py} ${../languages} "$out/share/kglobalaccel/nakar-shortcuts.desktop"
  desktop-file-validate "$out"/share/applications/*.desktop
  i="$out/share/icons/hicolor/scalable/apps"; mkdir -p "$i"; cp ${../brand/icons}/*.svg "$i/"; cp ${../brand/symbol-nacre.svg} "$i/org.nakar.welcome.svg"
  cp -r ${../brand/icons/theme} "$out/share/icons/nakar"
  # Files as the desktop file manager and Open/Save dialog for other apps
  mkdir -p "$out/share/dbus-1/services" "$out/share/xdg-desktop-portal/portals"
  service() { printf '[D-BUS Service]\nName=%s\nExec=%s files %s\n' "$1" "$out/bin/nakar" "$2" >"$out/share/dbus-1/services/$1.service"; }
  service org.freedesktop.FileManager1 manager
  service org.freedesktop.impl.portal.desktop.nakar picker
  printf '[portal]\nDBusName=org.freedesktop.impl.portal.desktop.nakar\nInterfaces=org.freedesktop.impl.portal.FileChooser;\nUseIn=KDE;\n' >"$out/share/xdg-desktop-portal/portals/nakar.portal"
  makeWrapper ${program}/bin/nakar "$out/bin/nakar" \
    --set-default NAKAR_DATA "$out/share/nakar" \
    --set-default NAKAR_LANGUAGES "$out/share/nakar/languages" \
    --set-default NAKAR_WINDOWS ${windows} \
    --set-default NAKAR_BLESH ${blesh}/share/blesh/ble.sh \
    --set-default NAKAR_BIN "$out/bin/nakar" \
    --set-default NAKAR_RUNE "${rune}/bin" \
    --suffix PATH : "${lib.makeBinPath [
      quickshell ffmpeg curl yt-dlp iproute2 wl-clipboard libjpeg_turbo satty libarchive _7zz libgsf udisks util-linux qpdf squashfsTools
      reader kdePackages.libkscreen pulseaudio pipewire cups jq gawk dbus kdePackages.kwin
    ]}" \
    --suffix QML2_IMPORT_PATH : "${lib.makeSearchPath "lib/qt-6/qml" (qt ++ [ language ])}" \
    --suffix QT_PLUGIN_PATH : "${lib.makeSearchPath "lib/qt-6/plugins" (qt ++ [ language ])}" \
    --prefix GIO_EXTRA_MODULES : "${glib-networking}/lib/gio/modules" \
    --prefix GST_PLUGIN_SYSTEM_PATH_1_0 : "${lib.makeSearchPath "lib/gstreamer-1.0" (with gst_all_1; [
      gstreamer.out gst-plugins-base gst-plugins-good gst-plugins-bad gst-plugins-ugly gst-libav pipewire
    ])}"
''
