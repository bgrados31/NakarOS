# What is needed to create themes, apps, and NakarOS itself. Off by default: turned on in Settings › Updates
# (or with `nakar.create.enable = true;` in configuration.nix) and downloaded then.
{ config, lib, pkgs, ... }:
let nakar = pkgs.callPackage ./nakar.nix { };
in {
  options.nakar.create.enable = lib.mkEnableOption "tools to create themes and apps";
  config = lib.mkIf config.nakar.create.enable {
    # Claude Code is not free software; everything else is
    nixpkgs.config.allowUnfreePackages = [ "claude-code" ];
    environment.systemPackages = with pkgs; [
      t3code claude-code codex
      bun nodejs python3 cargo rustc rustfmt clippy rust-analyzer gcc pkg-config cmake gnumake
      gh ripgrep fd jq librsvg qemu_kvm
    ];
    programs = {
      git = { enable = true; lfs.enable = true; };
      # Prebuilt programs (npm, bunx, VS Code…) expect a regular Linux
      nix-ld.enable = true;
      direnv.enable = true;
    };
    nix.settings.experimental-features = [ "nix-command" "flakes" ];
    # The NakarOS guide, handy for every agent from the first login
    systemd.user.services.nakar-agents = {
      description = "Gives agents the NakarOS guide";
      wantedBy = [ "default.target" ];
      serviceConfig = { Type = "oneshot"; ExecStart = "${nakar}/bin/nakar agents connect claude codex other"; };
    };
  };
}
