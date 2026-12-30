{
  description = "NakarOS, a desktop with themes that cannot break anything";
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/278fc0985ac9e8660f513971a9192699f0b63dd1";
    cachyos.url = "github:xddxdd/nix-cachyos-kernel/release";
  };

  outputs = { nixpkgs, cachyos, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      nakar = pkgs.callPackage ./nix/nakar.nix { };
      language = pkgs.callPackage ./nix/language.nix { };
      desktop = ./nix/nakaros.nix;
      kernel = { pkgs, ... }: {
        nixpkgs.overlays = [ cachyos.overlays.pinned ];
        boot.kernelPackages = pkgs.cachyosKernels.linuxPackages-cachyos-lts;
      };
      live = extra: nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          (nixpkgs + "/nixos/modules/installer/cd-dvd/installation-cd-graphical-base.nix")
          ./nix/installer.nix
        ] ++ extra;
      };
      standard = live [ { image.baseName = nixpkgs.lib.mkForce "nakaros-standard-x86_64"; } ];
      experimental = live [ kernel { image.baseName = nixpkgs.lib.mkForce "nakaros-cachyos-lts-x86_64"; } ];
    in {
      nixosModules = { default = desktop; inherit desktop kernel; };
      nixosConfigurations = { inherit standard experimental; };
      packages.${system} = {
        default = nakar;
        inherit nakar;
        nakar-language = language;
        nakar-rune = pkgs.callPackage ./nix/rune.nix { };
        nakar-windows = pkgs.callPackage ./nix/windows.nix { };
        probe-system = pkgs.linkFarm "nakaros-system-test" (map (part: { name = part; path = (pkgs.callPackage ./tests/system/system.nix { inherit part; }).driver; }) [ "keys" "life" "settings" "finger" ]);
        probe-installer = (standard.extendModules { modules = [ { virtualisation.vmVariant = ./tests/installer/live.nix; } ]; }).config.system.build.vm;
        probe-boot = pkgs.callPackage ./tests/boot/boot.nix { };
        probe-screens = pkgs.callPackage ./tests/boot/screens.nix { };
        probe-face = pkgs.callPackage ./tests/boot/face.nix { };
        probe-touchpad = pkgs.callPackage ./tests/hardware/touchpad.nix { };
        vm = pkgs.writeShellApplication {
          name = "nakar-vm";
          runtimeInputs = [ pkgs.qemu_kvm pkgs.coreutils ];
          runtimeEnv.NAKAR_OVMF = toString pkgs.OVMF.fd;
          text = builtins.readFile ./scripts/vm.sh;
        };
        # Everything an installed NakarOS is made of: scripts/release.sh publishes what the official store does not have
        pieces = pkgs.writeText "nakaros-pieces" (nixpkgs.lib.concatMapStringsSep "\n" toString
          (import ./installer/model.nix { inherit pkgs; inherit (nixpkgs) lib; sources = standard.config.environment.etc."nakar/sources".source; }).parts);
        iso = standard.config.system.build.isoImage;
        iso-cachyos = experimental.config.system.build.isoImage;
      };
      checks.${system} = { inherit nakar; };
      devShells.${system}.default = pkgs.mkShell {
        packages = [ pkgs.cargo pkgs.rustc pkgs.rustfmt pkgs.clippy pkgs.pkg-config pkgs.gst_all_1.gstreamer pkgs.libarchive pkgs.libxkbcommon ];
      };
    };
}
