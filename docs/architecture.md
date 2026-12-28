# How NakarOS is built

NakarOS is a desktop operating system. Underneath is NixOS; windows are managed by KWin, and system services (power, networking, permissions)
come from KDE. Everything you see on screen is custom-built.

## The layers

```
 Theme           colors, font, wallpapers, and optionally its own bar, dock, launcher…  themes/ ~/.local/share/nakar/themes/
   ▲ receives a single object: `nakar`
 Base            loads the theme, provides computer data, and recovers on failure        base/          (Quickshell, QML)
   ▲ short commands and JSON messages
 nakar binary    files, music, store, settings, screenshots, computer notifications      rust/          (Rust)
   ▲ D-Bus
 KWin and KDE services · PipeWire · NetworkManager · UPower
   ▲
 NixOS           what gets installed, how it boots, and how to roll back                 nix/
```

Each layer only talks to the one next to it. A theme never calls KWin or spawns commands: if a piece of data is missing, it gets added to the base for every theme.

## Directory layout

| Folder | Contents |
|---|---|
| `base/` | The desktop: `shell.qml` ties everything together; `Theme.qml` reads the theme; `Windows`, `Apps`, `System`, `Notices`, `Desktops`, `Mode`, `Prefs`… are what every theme receives. `neutral/` is the fallback look, and `template/` is a starter theme |
| `themes/tide/` | The built-in theme, light and dark. The best example of a complete theme |
| `apps/` | One folder per app. `shell.qml` is the engine (state, actions, and keyboard shortcuts) and `nacre/` is the visual layer. The engine of `terminal` is the one of Konsole (`nix/terminal.nix`, with a patch) and what bash reads in it is in `apps/terminal/shell` |
| `components/Nakar/` | Shared building blocks: `Nacre` (the design system), `Parts` (common controls), `Panels` (control center, today, notifications…), `Widgets` (widget base and card), `Files`, `Hours`, `Index` |
| `rust/` | A single binary, `nakar`, with one module per task |
| `windows/` | Two KWin modules: the title bar, corner rounding, and shadow for every window, plus tiling slot order |
| `login/`, `lock/` | Login and lock screens |
| `language/`, `languages/` | The UI translation module and one file per language |
| `brand/` | Logo, font, wallpapers, icons, sounds, and boot screen |
| `nix/`, `installer/` | The installable system, updates, and installation image. How it installs: [installer.md](installer.md) |
| `drivers/` | What one model of computer needs and Linux does not bring. `nix/computers.nix` puts it on; `nix build .#probe-touchpad` tries it with made-up computers |
| `agents/` | The guide for AI agents |
| `tests/` | Test suites. None of them touch the user's live session or hardware |

## What happens at boot

1. NixOS boots and displays the login screen (`login/`, running on SDDM), light or dark depending on the user's preference.
2. The `nakaros` session prepares its environment (`nakar session prepare`) and starts KWin along with KDE services.
3. The `nakar-desktop` user service launches `base/shell.qml` with the selected theme.
4. If the desktop crashes, it restarts within one second. If it crashes four times in a minute, Plasma starts as a fallback: never a blank screen.

## On an installed system

| Path | Contents |
|---|---|
| `/run/current-system/sw/share/nakar/` | The base, built-in themes, apps, and this guide. Read-only: updated with each system generation |
| `~/.local/share/nakar/themes/` | User themes |
| `~/.local/share/nakar/widgets/` | Widgets shared across themes |
| `~/.config/nakar/widgets.json` | Which widgets each theme uses, where they sit, and their options |
| `~/.local/share/nakar/voice/` | Downloaded speech recognition and voice models for Nako |
| `~/.config/nakar/mascot.json`, `sky.json` | Nako's appearance and permissions; the weather city, if chosen |
| `~/.config/nakar/` | Preferences chosen in Settings |
| `~/.local/state/nakar/` | Active theme (`theme`), mode (`mode`, `mode-now`), graphics quality level, and per-app state |
| `/etc/nixos/configuration.nix` | The system configuration for this computer. Imports `/etc/nixos/nakaros/nix/nakaros.nix` |
| `/etc/nixos/nakaros-machine.nix` | Machine-specific configuration, such as the NVIDIA driver. Written by NakarOS |

`journalctl --user -u nakar-desktop -e` shows desktop errors. `nakar theme state` reports which part of a theme failed to load.

## Decisions that don't change without discussion

- **A theme cannot break the system.** Any part of a theme that fails is replaced piece by piece with the neutral fallback.
- **The theme contract only grows.** Everything `nakar` exposes to themes today will remain available: older themes keep working on newer releases.
- **Battery comes first.** Nothing redraws if nothing changes; data arrives via events, never by polling every second.
- **Modest hardware matters.** `nakar machine` picks `complete`, `balanced`, or `light`, and everything remains equally usable across all three.
- **The code is in English in the code**, and each language is a file in `languages/`.
- **Themes execute code.** Installing a third-party theme requires the same trust as installing a program.
