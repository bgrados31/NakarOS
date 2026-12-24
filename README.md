<div align="center">

<img src="brand/symbol-nacre.svg" width="96" alt="">

# NakarOS

**A complete desktop operating system on NixOS, with its own look, light and dark modes, and themes that never break anything.**

**[Website and download](https://nakaros.vercel.app/)**

[Español](README.es.md) · [Architecture](docs/architecture.md) · [Create a theme](docs/create-a-theme.md) · [Create an app](docs/create-an-app.md)

</div>

![The NakarOS desktop in light mode](docs/img/desktop-light.jpg)

NakarOS is more than a theme: it ships with its own boot menu, login screen, desktop, window frames, and apps.
It is designed so someone coming from Windows can use it right away without a learning curve, while anyone who wants to reshape the whole desktop can do so.

> **In development.** Tested in virtual machines and not yet daily-driven on real hardware.

## What it looks like

| | |
|---|---|
| ![Dark mode](docs/img/desktop-dark.jpg) | ![Launcher](docs/img/start.jpg) |
| **Light and dark.** Dark mode is true black. Switch manually or by time of day. | **Launcher.** Searches apps, files, and settings, and does quick math. |
| ![Gallery](docs/img/gallery.jpg) | ![Player](docs/img/player.jpg) |
| **Gallery.** Photos by date, albums, favorites, and a built-in editor. | **Player.** Music and video, with lyrics and a queue. |
| ![Documents](docs/img/documents.jpg) | ![Settings](docs/img/settings.jpg) |
| **Documents.** Read, annotate, and organize PDFs. | **Settings.** The whole computer in one place, in plain language. |
| ![Control Center](docs/img/control.jpg) | ![Boot menu](docs/img/boot.jpg) |
| **Control Center.** Network, sound, brightness, and media playback. | **Boot.** Coexists with Windows and detects it automatically. |
| ![Nako with an umbrella next to the weather widget](docs/img/nako.jpg) | ![The theme creator](docs/img/creator.jpg) |
| **Nako.** Alerts, helps out, and bundles up when it rains. | **Theme creator.** Pick one color and everything else follows. |

![The login screen, dark and light](docs/img/input.jpg)

## What's included

- **Built-in apps**: Files, Gallery, Player, Music, Documents, Archives, Store, Activity, Clock, Calculator, Capture, Settings, Themes, and Welcome.
- **One consistent look for every window**, including third-party apps: the same corner curve, the same title bar, and the same buttons.
- **Full themes**: colors, font, bar, dock, launcher, widgets, and even the visual face of every app. If a theme breaks, the desktop falls back to a neutral look and everything stays open.
- **Nako, a little crab living in the bar**: strolls around, plays, notifies you about alarms, battery, downloads, or rain, and carries out typed or spoken requests offline. Drop a photo on it to resize it, study together in focus mode, remember where you left your keys, send messages in a bottle, and keep what it finds on its beach. With your own accounts, it can also ask an AI agent and watch GitHub. [More](docs/mascot.md)
- **A gallery of themes, wallpapers, and lock screens**: see how each one looks by day and by night, get it with one click, and share your own from the same app. [More](docs/gallery.md)
- **Per-theme widgets**: each theme remembers its own widgets, and any theme can borrow another theme's widgets and give them its own look.
- **Theme creator**: generate a full, always-legible light and dark palette from a single color or photo. No coding required.
- **Updates that explain themselves**: Nako tells you when there's a new version and what it brings, and warns you first if it changes something important. Nothing is installed until you say yes, and you can always roll back from Settings or from the boot menu. [More](docs/updates.md)
- **Spanish and English**, with one file per language so adding another is easy.
- **Built for AI agents**: a guide that Claude Code, Codex, and other agents read to create themes and apps without breaking the system.

## Try it

[Download it from the website](https://nakaros.vercel.app/#download), write it to a USB stick, and start the computer from it. The page explains each step.

The live image boots NakarOS without touching your disk. Its [installer](docs/installer.md) asks a few short questions, works without an internet connection, and picks the right driver for your graphics card.
On a computer with Windows, you can install alongside it, replace it, or use the whole disk, encrypted if you like. Back up your files first.

**Secure Boot has to be off** for now: the image is not signed by Microsoft, so a computer with it on refuses to start it. [How to turn it off](docs/installer.md#starting-the-disc).

![The installer: the computer and its graphics cards, and sharing the disk with Windows](docs/img/installer.jpg)

To build the image yourself, with [Nix](https://nixos.org/download/) and *flakes* enabled:

```sh
nix build .#iso                                 # the installation image, in result/iso
nix run .#vm -- live FOLDER result/iso/*.iso    # try and install it in a virtual machine
nix run .#vm -- disk FOLDER                     # boot the installed system
```

If you already run NixOS, you can add it to your configuration:

```nix
{
  inputs.nakaros.url = "github:bgrados31/NakarOS";
  outputs = { nixpkgs, nakaros, ... }: {
    nixosConfigurations.machine = nixpkgs.lib.nixosSystem {
      modules = [ ./configuration.nix nakaros.nixosModules.default ];
    };
  };
}
```

## Create a theme

```sh
nakar theme new forest   "Forest"   # creates the folder, ready to run
nakar theme test forest             # opens it in a separate desktop and saves screenshots
nakar theme use forest               # applies it for real
```

Read the full guide in [docs/create-a-theme.md](docs/create-a-theme.md). You never need to touch the base system or another theme.

### With an agent

In **Settings › Updates › Creator tools**, you can install T3 Code, Claude Code, Codex, and the development tools in one click.
Agents receive the NakarOS guide as a *skill* ([agents/nakaros](agents/nakaros/SKILL.md)), using the open
[Agent Skills](https://agentskills.io) format. To connect it to other agents:

```sh
nakar agents                     # lists agents on this computer and whether they have the skill
nakar agents connect             # connects it to every detected agent
nakar agents connect other       # for any agent that reads ~/.agents/skills
nakar agents obsidian ~/Notes    # as linked notes in Obsidian
```

After that, just ask: "create a NakarOS theme inspired by a forest at night".

## How it is built

NixOS provides the system, KWin manages windows, and [Quickshell](https://quickshell.org) handles rendering. Everything outside rendering lives in a single Rust binary, `nakar`.

| Folder | Contents |
| --- | --- |
| `base/` | The desktop engine: loads themes, exposes system data, and recovers from errors |
| `themes/tide/` | The built-in theme |
| `apps/`, `components/` | Built-in apps and their shared UI components |
| `windows/` | Corner rounding, shadow, title bar, and buttons for every app |
| `login/`, `lock/` | Login screen and lock screen |
| `rust/` | The `nakar` binary |
| `language/`, `languages/` | The translation layer and one file per language. The code is in English |
| `brand/` | Logo, font, wallpapers, icons, and boot screen |
| `nix/`, `installer/` | The OS, updates, and installation image |
| `releases/`, `VERSION` | What each version brought, and the current one |
| `site/` | The [website](https://nakaros.vercel.app/), published with `scripts/site.sh` |
| `agents/` | The guide for AI agents |
| `docs/` | [Architecture](docs/architecture.md), [design rules](docs/design-rules.md), [themes](docs/create-a-theme.md), [apps](docs/create-an-app.md), [the installer](docs/installer.md), [updates](docs/updates.md), and [languages](docs/languages.md) |

## Development

```sh
nix develop                                         # development shell
tests/base/run.sh                                # desktop tests on virtual displays
tests/apps/run.sh gallery themes/tide OUTPUT
tests/languages/run.sh                             # verify no string is left untranslated
nix build .#probe-system .#probe-boot        # full system and boot menu in virtual machines
scripts/check-iso.sh                                # verify the ISO matches what gets installed, with no personal data
```

No test touches the user's live session or hardware. Before making changes, read [AGENTS.md](AGENTS.md)—it applies to both humans and agents.

## License

NakarOS is free software: use it, study it, change it, and share it under the [GNU GPL, version 3](LICENSE) or later. If you share a changed version, share its changes too.

The Figtree typeface has [its own license](brand/type/OFL.txt) (SIL OFL), and the wallpapers and Nako's artwork are [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Windows, NVIDIA, and other names belong to their owners, and NakarOS is not affiliated with them.
