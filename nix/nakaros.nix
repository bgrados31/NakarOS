# NakarOS as a system: its session, its apps, and what they need from the computer. Drawn by `nakar`; underneath sit KDE's services
# (windows, power, permissions, network). Plasma is not shown: its desktop only appears if ours fails to start.
{ config, lib, pkgs, ... }:
let
  nakar = pkgs.callPackage ./nakar.nix { };
  kde = pkgs.kdePackages;
  session = pkgs.runCommand "nakaros-session" { passthru.providedSessions = [ "nakaros" ]; } ''
    mkdir -p $out/share/wayland-sessions
    cat >$out/share/wayland-sessions/nakaros.desktop <<'X'
    [Desktop Entry]
    Name=NakarOS
    Comment=The NakarOS desktop
    Exec=${enter}
    TryExec=${kde.plasma-workspace}/bin/startplasma-wayland
    DesktopNames=KDE
    Type=Application
    X
  '';
  # The NAKAR_SESSION flag reaches session services: it starts our desktop instead of Plasma's
  enter = pkgs.writeShellScript "nakaros-enter" ''
    export NAKAR_SESSION=1 XDG_SESSION_DESKTOP=nakaros PLASMA_DEFAULT_SHELL=org.nakar.lock
    # via the system symlink: the path remains valid after updates
    NAKAR_GTK=/run/current-system/sw/share/nakar/gtk ${nakar}/bin/nakar session prepare || true
    # On a computer with two graphics cards, whether the powerful one does everything
    own=(NAKAR_SESSION PLASMA_DEFAULT_SHELL)
    while IFS= read -r line; do export "$line"; own+=("''${line%%=*}"); done < <(${nakar}/bin/nakar session graphics)
    ${kde.plasma-workspace}/bin/startplasma-wayland; output=$?
    systemctl --user unset-environment "''${own[@]}" || true
    exit $output
  '';
  # The username and password screen
  input = pkgs.runCommand "nakaros-login" { } ''
    d=$out/share/sddm/themes/nakaros; mkdir -p $d/wallpapers
    cp -r ${../login}/. $d/; cp ${../components/Nakar/Parts/Strokes.js} $d/Strokes.js; cp ${../lock/org.nakar.lock/contents/lockscreen/Facts.qml} $d/Facts.qml
    cp -r ${../themes/tide/fonts} $d/fonts
    cp ${../themes/tide/wallpapers}/{lagoon,abyss}.jpg $d/wallpapers/
  '';
  # The letters of the terminal and the code editors, and the little drawings many of their programs use
  letters = pkgs.runCommand "nakaros-letters" { } ''
    d=$out/share/fonts/truetype; mkdir -p $d
    cp ${pkgs.jetbrains-mono}/share/fonts/truetype/JetBrainsMono-{Regular,Italic,Bold,BoldItalic}.ttf ${pkgs.nerd-fonts.symbols-only}/share/fonts/truetype/NerdFonts/Symbols/SymbolsNerdFontMono-Regular.ttf $d/
  '';
  # System programs opened from Settings or on their own: hidden from the launcher
  hidden = lib.hiPrio (pkgs.runCommand "nakaros-hidden" { } ''
    mkdir -p $out/share/applications
    for a in cups org.kde.drkonqi.coredump.gui org.kde.kinfocenter org.kde.kwalletmanager org.kde.kmenuedit org.kde.plasma.emojier org.kde.plasma-systemmonitor kdesystemsettings systemsettings; do
      printf '[Desktop Entry]\nType=Application\nName=%s\nNoDisplay=true\nExec=true\n' $a >$out/share/applications/$a.desktop
    done
  '');
  gstPath = lib.makeSearchPath "lib/gstreamer-1.0" (with pkgs.gst_all_1; [
    gstreamer.out gst-plugins-base gst-plugins-good gst-plugins-bad gst-plugins-ugly gst-libav pkgs.pipewire
  ]);
  ini = pkgs.formats.ini { };
  # Figtree, NakarOS's font (installed by brand.nix), for all programs so external windows do not clash
  font = body: weight: "Figtree,${toString body},-1,5,${toString weight},0,0,0,0,0,0,0,0,0,0,1";
  apps = {
    files = [ "inode/directory" ];
    gallery = [ "image/jpeg" "image/png" "image/webp" "image/gif" "image/avif" "image/heif" "image/bmp" "image/tiff" "image/svg+xml"
      "video/mp4" "video/x-matroska" "video/webm" "video/quicktime" "video/x-msvideo" "video/mpeg" "video/ogg" "video/x-m4v" "video/x-ms-wmv" "video/3gpp" "video/mp2t" ];
    music = [ "audio/mpeg" "audio/flac" "audio/ogg" "audio/mp4" "audio/x-m4a" "audio/x-wav" "audio/vnd.wave" "audio/x-vorbis+ogg" "audio/x-opus+ogg" "audio/x-flac" "audio/opus" "audio/aac" "audio/x-mpegurl" ];
    documents = [ "application/pdf" "text/plain" "text/markdown" "text/csv" ];
    packages = [ "application/zip" "application/x-7z-compressed" "application/vnd.rar" "application/x-tar" "application/x-compressed-tar" "application/gzip" ];
    bottle = [ "application/x-nakar-bottle" ];
    themes = [ "application/x-nakar-theme" ];
    store = [ "application/vnd.flatpak" "application/vnd.flatpak.ref" "application/vnd.appimage" ];
  };
  # Every way of writing dates and numbers in the languages NakarOS speaks. They are always the same ones, whatever the person
  # chooses: that way the disc already carries them and there is nothing to build when installing
  countries = {
    de = [ "AT" "BE" "CH" "DE" "IT" "LI" "LU" ];
    en = [ "AU" "BW" "CA" "DK" "GB" "HK" "IE" "NZ" "PH" "SG" "US" "ZA" "ZW" ];
    es = [ "AR" "BO" "CL" "CO" "CR" "DO" "EC" "ES" "GT" "HN" "MX" "NI" "PA" "PE" "PR" "PY" "SV" "US" "UY" "VE" ];
    fr = [ "BE" "CA" "CH" "FR" "LU" ];
    id = [ "ID" ];
    it = [ "CH" "IT" ];
    ja = [ "JP" ];
    ko = [ "KR" ];
    nl = [ "BE" "NL" ];
    pl = [ "PL" ];
    pt = [ "BR" "PT" ];
    ru = [ "RU" "UA" ];
    tr = [ "CY" "TR" ];
    uk = [ "UA" ];
    zh = [ "CN" "HK" "SG" "TW" ];
  };
in {
  options.nakar.locales = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = lib.concatLists (lib.mapAttrsToList (language: map (c: "${language}_${c}.UTF-8/UTF-8")) countries);
    description = "Languages and regional formats included in the system.";
  };
  imports = [ ./brand.nix ./screens.nix ./face.nix ./update.nix ./boot.nix ./create.nix ./person.nix ./computers.nix ./finger.nix ];

  config = {
  # The newest kernel, not the long-lived one: a laptop bought this year has a Wi-Fi card that only the newest knows.
  # tests/hardware/wifi.sh checks that the usual ones are known and have their firmware.
  boot.kernelPackages = lib.mkDefault pkgs.linuxPackages_latest;
  i18n.glibcLocales = lib.mkDefault (pkgs.glibcLocales.override { allLocales = false; locales = lib.sort lib.lessThan (lib.unique (config.nakar.locales ++ config.i18n.supportedLocales)); });
  services.desktopManager.plasma6.enable = true;
  # Two weights nobody uses: the sound backend of old KDE players (all of VLC, with Java) and the robotic voices for a second
  # reading engine. The screen reader keeps its own, which covers the same languages.
  nixpkgs.overlays = [ (final: prev: { kdePackages = prev.kdePackages.overrideScope (_: was: {
    phonon-vlc = final.emptyDirectory;
    # Plasma's own widgets and its page about the computer: ours are others, and these two bring a whole browser and 3D demos
    kdeplasma-addons = final.emptyDirectory; kinfocenter = final.emptyDirectory;
    # Another whole browser, for the sign-in page of a kind of company VPN that is not included either
    plasma-nm = was.plasma-nm.overrideAttrs (o: { cmakeFlags = (o.cmakeFlags or [ ]) ++ [ "-DBUILD_OPENCONNECT=OFF" ]; buildInputs = lib.filter (p: !lib.elem (lib.getName p) [ "qtwebengine" "openconnect" ]) o.buildInputs; });
  });
    # The drivers' firmware without what never goes in a PC: phones and boards (Qualcomm keeps its modems), switches, and routers.
    # It starts from the official piece, already compressed, so each computer can make its own without downloading it from us
    microcode-amd = prev.microcode-amd.override { inherit (prev) linux-firmware; };
    linux-firmware = final.runCommandLocal "nakaros-firmware-${prev.linux-firmware.version}" { inherit (prev.linux-firmware) version meta; passthru.compressFirmware = false; } ''
      mkdir -p $out/lib; cp -r --no-preserve=mode ${final.compressFirmwareZstd prev.linux-firmware}/lib/firmware $out/lib/; cd $out/lib/firmware
      find qcom -mindepth 1 -maxdepth 1 ! -name 'sdx*' -exec rm -r {} +
      rm -r mellanox mrvl/prestera netronome dpaa2 mediatek/mt7996 mediatek/mt8*
      find . -xtype l -delete
    '';
  }) ];
  # The usual fonts, without a second Chinese and Japanese one, and another made of dots
  fonts.enableDefaultPackages = lib.mkForce false;
  fonts.packages = with pkgs; [ dejavu_fonts freefont_ttf gyre-fonts liberation_ttf noto-fonts-cjk-sans noto-fonts-color-emoji letters ];
  fonts.fontconfig.defaultFonts.monospace = lib.mkBefore [ "JetBrains Mono" ];
  environment.sessionVariables = {
    TERMINAL = lib.mkDefault "nakar-terminal";
    # GStreamer plugins for lock screen and desktop videos (mp4/webm)
    GST_PLUGIN_SYSTEM_PATH_1_0 = gstPath;
  };
  # Every language of the C library, once more, only for AppImage programs: with ours is enough
  programs.appimage.package = let less = pkgs // { inherit (config.i18n) glibcLocales; }; in pkgs.appimage-run.override { buildFHSEnv = pkgs.buildFHSEnv.override { callPackage = lib.callPackageWith (less // { pkgs = less; }); }; };
  services.speechd.package = pkgs.speechd.override { espeak = pkgs.espeak.override { mbrolaSupport = false; }; };
  # The manual of every option is on the web; building it again with each change takes longer than the change
  documentation = { nixos.enable = lib.mkDefault false; doc.enable = lib.mkDefault false; info.enable = lib.mkDefault false; };
  # Identical files are kept once, each week, plugged in and with the lowest priority
  nix.optimise = { automatic = lib.mkDefault true; dates = lib.mkDefault [ "weekly" ]; };
  # Things our apps already do are not included twice. KDE's console and advanced settings stay as spares.
  environment.plasma6.excludePackages = with kde; [
    ark dolphin dolphin-plugins baloo-widgets elisa gwenview okular kate khelpcenter spectacle krdp discover plasma-workspace-wallpapers union
    qrca plasma-systemmonitor
  ];
  services.displayManager = {
    sessionPackages = lib.mkForce [ session ];
    defaultSession = "nakaros";
    sddm = {
      enable = lib.mkDefault true;
      theme = "nakaros";
      extraPackages = [ kde.qtmultimedia pkgs.qt6.qtimageformats kde.kimageformats ];      # films and WebP art of a theme's drawing
      # Texts in the system language: the same module as in apps
      settings.General.GreeterEnvironment = lib.concatStringsSep "," [
        "QT_WAYLAND_SHELL_INTEGRATION=layer-shell" "QML_XHR_ALLOW_FILE_READ=1" "QT_QPA_GENERIC_PLUGINS=nakarlanguage" "NAKAR_LANGUAGES=${nakar}/share/nakar/languages"
        "QT_PLUGIN_PATH=${pkgs.callPackage ./language.nix { }}/lib/qt-6/plugins"
        "GST_PLUGIN_SYSTEM_PATH_1_0=${gstPath}"
      ];
    };
  };

  # Each user writes here whether their login screen is light or dark (`nakar mode`); like /tmp, no one touches another user's
  systemd.tmpfiles.rules = [ "d /var/lib/nakar/login 1777 root root -" "d /var/lib/nakar/bottles 1777 root root -" ];      # and there, the letters in a bottle sent between them
  environment.pathsToLink = [ "/share/nakar" ];
  # language: the lock screen looks for it among the system QML modules
  environment.systemPackages = [ nakar input kde.qtmultimedia (pkgs.callPackage ./windows.nix { }) (pkgs.callPackage ./language.nix { }) ];
  environment.etc = {
    # The name of every graphics card, to show the person which one they have
    "nakar/pci.ids".source = "${pkgs.hwdata}/share/hwdata/pci.ids";
    # Settings checks it so it does not offer a password change that the configuration would undo
    "nakar/accounts-pinned" = lib.mkIf (!config.users.mutableUsers) { text = ""; };
    # Default colors for KDE programs; `nakar mode` switches them day and night. The look (windows/look) goes here
    # because on login KDE overwrites everything in /etc with its own: without it, KDE's border and colors would return
    "xdg/kdeglobals".text = lib.readFile ../themes/tide/schemes/NakarLight.colors + ''

      [KDE]
      LookAndFeelPackage=org.nakar.look
      [Icons]
      Theme=nakar
      [General]
      font=${font 10 400}
      menuFont=${font 10 400}
      toolBarFont=${font 10 400}
      TerminalApplication=nakar-terminal
      TerminalService=org.nakar.terminal.desktop
      smallestReadableFont=${font 9 400}
      [WM]
      activeFont=${font 10 600}
    '';
    # Overviews and window switcher: ours. Each user can change all of this in Settings.
    "xdg/kwinrc".source = ini.generate "kwinrc" {
      # "blendchanges" holds the picture still for a moment whenever KDE's colors change: that was the freeze between light and dark
      Plugins = { overviewEnabled = false; windowviewEnabled = false; desktopgridEnabled = false; blendchangesEnabled = false; };
      Effect-overview.BorderActivate = 9;
      Windows = { ElectricBorderMaximize = true; ElectricBorderTiling = true; };
      # Curve, shadow, and bar for all windows: windows/. The radius is set by the theme
      "org.kde.kdecoration2" = { library = "org.nakar.window"; theme = ""; ButtonsOnLeft = "M"; ButtonsOnRight = "IAX"; BorderSize = "None"; BorderSizeAuto = false; };
      Nakar.Radius = 20;
    };
    # Konsole stays as a spare, with our colors
    "xdg/konsolerc".source = ini.generate "konsolerc" { "Desktop Entry".DefaultProfile = "NakarOS.profile"; };
    "xdg/ksplashrc".source = ini.generate "ksplashrc" { KSplash = { Engine = "none"; Theme = "None"; }; };
    "xdg/kscreenlockerrc".text = lib.mkDefault ''
      [Greeter]
      WallpaperPlugin=org.kde.image

      [Greeter][Wallpaper][org.kde.image][General]
      Image=file://${nakar}/share/nakar/themes/tide/wallpapers/lagoon.jpg
    '';
    "xdg/baloofilerc".source = ini.generate "baloofilerc" { "Basic Settings" = { Indexing-Enabled = false; }; };
    "xdg/plasma-welcomerc".source = ini.generate "plasma-welcomerc" { General.LastSeenVersion = "99.0.0"; };
  };
  xdg.mime.defaultApplications = lib.concatMapAttrs (app: kinds: lib.genAttrs kinds (_: "org.nakar.${app}.desktop")) apps;

  # No KDE mail or calendar, no file indexer (we search with our own), and no crash dialogs showing internal paths
  programs.kde-pim.enable = false;
  systemd.services."drkonqi-coredump-processor@".wantedBy = lib.mkForce [ ];

  # What a permission is asked for is said by polkit, which only looks for translations inside glibc's own folder, where there are none
  systemd.services.polkit.serviceConfig.BindReadOnlyPaths = [ "-/run/current-system/sw/share/locale:${pkgs.glibc}/share/locale" ];

  systemd.user.services = {
    plasma-plasmashell = { overrideStrategy = "asDropin"; unitConfig.ConditionEnvironment = "!NAKAR_SESSION=1"; };
    # The password for what needs permission is asked by our own window (base/PasswordSlot.qml): there can only be one
    plasma-polkit-agent = { overrideStrategy = "asDropin"; unitConfig.ConditionEnvironment = "!NAKAR_SESSION=1"; };
    plasma-ksplash = { overrideStrategy = "asDropin"; unitConfig.ConditionEnvironment = "!NAKAR_SESSION=1"; };
    kunifiedpush-distributor = { overrideStrategy = "asDropin"; unitConfig.ConditionEnvironment = "!NAKAR_SESSION=1"; };
    nakar-desktop = {
      description = "The NakarOS desktop";
      wantedBy = [ "plasma-core.target" ];
      partOf = [ "graphical-session.target" ];
      after = [ "plasma-kwin_wayland.service" "graphical-session-pre.target" ];
      unitConfig = { ConditionEnvironment = "NAKAR_SESSION=1"; StartLimitIntervalSec = 60; StartLimitBurst = 4; OnFailure = "nakar-aid.service"; };
      # Everything opened from the desktop inherits its PATH: the user's, not the trimmed service PATH
      path = lib.mkForce [ ];
      serviceConfig = { ExecStart = "${nakar}/bin/nakar desktop"; Restart = "always"; RestartMode = "direct"; RestartSec = 1; Slice = "session.slice"; TimeoutStopSec = 5; };
    };
    # What friends send in Social. Only for whoever has come in: see docs/social.md
    nakar-social = {
      description = "What friends share in NakarOS";
      wantedBy = [ "nakar-desktop.service" ];
      partOf = [ "graphical-session.target" ];
      after = [ "nakar-desktop.service" ];
      unitConfig.ConditionPathExists = "%E/nakar/social/key";
      path = lib.mkForce [ ];
      serviceConfig = { ExecStart = "${nakar}/bin/nakar desktop social listen"; Restart = "on-failure"; RestartSec = 30; Slice = "background.slice"; TimeoutStopSec = 3; };
    };
    # Nako introduces the desktop the first time each user logs in, and never again. Waits for the desktop to be ready
    nakar-welcome = {
      description = "Welcome to NakarOS";
      wantedBy = [ "graphical-session.target" ];
      partOf = [ "graphical-session.target" ];
      after = [ "graphical-session.target" "nakar-desktop.service" ];
      unitConfig = { ConditionEnvironment = "NAKAR_SESSION=1"; ConditionPathExists = "!%S/nakar/welcome"; };
      path = lib.mkForce [ ];
      serviceConfig = { StateDirectory = "nakar"; ExecStartPre = "${pkgs.coreutils}/bin/touch %S/nakar/welcome"; ExecStart = "${nakar}/bin/nakar desktop tour"; Slice = "app.slice"; };
    };
    # "direct": without it, every restart counts as a failure and the fallback would trigger immediately.
    # If it exits four times in a minute, the Plasma desktop appears: never a blank screen
    nakar-aid = {
      description = "Fallback desktop";
      partOf = [ "graphical-session.target" ];
      path = lib.mkForce [ ];
      serviceConfig = { Environment = "PLASMA_DEFAULT_SHELL=org.kde.plasma.desktop"; ExecStartPre = "-${pkgs.coreutils}/bin/rm -f %t/nakar-bar.json"; ExecStart = "${kde.plasma-workspace}/bin/plasmashell --no-respawn"; Slice = "session.slice"; };
    };
    # and with it, KDE's window for the password: ours went away with the desktop
    nakar-aid-password = {
      description = "The password window of the emergency desktop";
      wantedBy = [ "nakar-aid.service" ];
      partOf = [ "nakar-aid.service" ];
      path = lib.mkForce [ ];
      serviceConfig = { ExecStart = "${kde.polkit-kde-agent-1}/libexec/polkit-kde-authentication-agent-1"; Slice = "session.slice"; };
    };
  };

  # Open and save dialogs for other programs are Files'
  xdg.portal.extraPortals = [ nakar ];
  xdg.portal.config.kde = { default = [ "kde" "gtk" ]; "org.freedesktop.impl.portal.FileChooser" = [ "nakar" "kde" ]; "org.freedesktop.impl.portal.Secret" = [ "kwallet" ]; };
  services.dbus.packages = [ nakar ];

  # Store: Flathub, AppImage, and Nix programs in each user's account
  services.flatpak.enable = true;
  programs.firefox = {
    enable = lib.mkDefault true;
    languagePacks = [ "de" "es-ES" "es-MX" "fr" "id" "it" "ja" "ko" "nl" "pl" "pt-BR" "pt-PT" "ru" "tr" "uk" "zh-CN" "zh-TW" ];
    # Opens on the home page without welcome screens
    # RequestedLocales empty: uses the system language
    policies = { RequestedLocales = ""; OverrideFirstRunPage = ""; OverridePostUpdatePage = ""; DontCheckDefaultBrowser = true; UserMessaging = { SkipOnboarding = true; FeatureRecommendations = false; };
      # It asks where to save each download. Only how it comes: anyone can change it in its settings
      Preferences."browser.download.useDownloadDir" = { Value = false; Status = "default"; };
    };
  };
  # GTK programs: the theme following KDE colors, our icons, our font, and the three window buttons
  programs.dconf.profiles.user.databases = [ { settings = {
    "org/gnome/desktop/interface" = { gtk-theme = "Breeze"; icon-theme = "nakar"; cursor-theme = "breeze_cursors"; font-name = "Figtree 10"; };
    "org/gnome/desktop/wm/preferences".button-layout = "icon:minimize,maximize,close";
  }; } ];
  programs.appimage = { enable = true; binfmt = true; };
  nix.settings.experimental-features = [ "nix-command" "flakes" ];

  networking.networkmanager.enable = lib.mkDefault true;
  # Sharing the connection: whoever joins has to be able to ask for an address and for names. Only NetworkManager answers there, and only while sharing
  networking.firewall.interfaces."wl+" = { allowedUDPPorts = [ 53 67 ]; allowedTCPPorts = [ 53 ]; };
  # The person chooses the charge the battery stops at, without a password
  services.udev.extraRules = ''
    ACTION=="add|change", SUBSYSTEM=="power_supply", ATTR{type}=="Battery", ATTR{charge_control_end_threshold}=="?*", RUN+="${pkgs.coreutils}/bin/chgrp wheel /sys%p/charge_control_end_threshold", RUN+="${pkgs.coreutils}/bin/chmod g+w /sys%p/charge_control_end_threshold"
  '';
  hardware.bluetooth.enable = lib.mkDefault true;
  hardware.graphics.extraPackages = [ pkgs.intel-media-driver pkgs.intel-vaapi-driver ];      # hardware video decoding on Intel GPUs, new and old
  security.rtkit.enable = lib.mkDefault true;      # glitch-free audio when the computer is busy
  services.pipewire = { enable = true; alsa.enable = lib.mkDefault true; pulse.enable = lib.mkDefault true; };
  services.printing.enable = lib.mkDefault true;
  services.avahi = { enable = lib.mkDefault true; nssmdns4 = lib.mkDefault true; };
  zramSwap.enable = lib.mkDefault true;
  };
}
