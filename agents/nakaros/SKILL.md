---
name: nakaros
description: How NakarOS (a desktop operating system built on NixOS, KWin, and Quickshell) is structured and how to create, edit, test, and fix its themes, widgets, and apps. Use this skill whenever NakarOS or Nakar is mentioned, or whenever working on a theme, wallpaper, bar, dock, launcher, widget, colors, desktop rice, theme.json, the `nakar` CLI, or QML files under ~/.local/share/nakar—even if the guide is not named explicitly. Use it whenever the user wants to theme, customize, debug, or build apps for a NakarOS desktop.
compatibility: A computer with NakarOS installed, or a copy of its source repository. Theme tests require user systemd and KWin.
metadata:
  version: "1"
---

# NakarOS

A desktop with fully swappable themes. The base provides data and actions; the theme decides how everything looks.
The key idea is that **a theme can never break the system**: if a piece fails, the base substitutes its own fallback. That is why you can experiment safely,
and why a theme never touches the base.

## Before you start, check where you are

- **Installed system** (`/run/current-system/sw/share/nakar` exists): the base is read-only. User themes live in
  `~/.local/share/nakar/themes/ID`. No `sudo` or rebuild is needed.
- **NakarOS source repo** (`base/` and `AGENTS.md` exist at the root): read `AGENTS.md`. `scripts/nakar-theme` does the same thing as `nakar theme`.

In both cases, `B` is the directory containing `base/`, `themes/`, and `components/`. Real examples live there—read them before inventing anything.

## What to read for each task

| Task | Read |
|---|---|
| A theme, wallpaper, colors, bar, dock, or widget | [references/create-a-theme.md](references/create-a-theme.md). The complete contract: what `theme.json` accepts and what `nakar` exposes |
| Making a layout tidy, or drawing any screen | [references/design-rules.md](references/design-rules.md). Mandatory |
| Creating or editing an app | [references/create-an-app.md](references/create-an-app.md) |
| Understanding the system, debugging an issue, finding where something is stored | [references/architecture.md](references/architecture.md) |
| Strings or translations | [references/languages.md](references/languages.md) |

## If the user only wants new colors or a wallpaper

You do not need a folder from scratch. A theme can derive from another, inherit its views, and override only data; the desktop updates immediately:

```
nakar desktop themes create tide "My theme"       # returns its id
nakar desktop themes colors PHOTO                # suggested colors if an image is provided
echo '{"accent": "#7a4dff"}' | nakar desktop themes edit my-theme      # regenerates legible light and dark palettes
```

The user can do the exact same thing interactively in Settings › Themes and widgets. Everything else `edit` accepts is documented in the theme guide.

## Creating a theme

1. **Ask or infer the concept** in one sentence: mood, light or dark, what should feel distinct. If an image is provided, extract colors from it.
2. Run `nakar theme new ID "Name"`. It starts from a working template and prints the folder path.
3. **Start with data** (`theme.json`): light and dark colors (`dark`), font, corner radius, and wallpaper. That alone updates the
   desktop and every app. It has the biggest visual impact and the lowest risk of breaking.
4. **Next, add custom views** (`views`), one at a time. Copy the one from `B/base/neutral/` (minimal; for a bar, start from its `Dock.qml`) or from
   `B/themes/tide/` (full-featured) and modify it so you inherit already-solved details like keyboard focus, multi-monitor support, or desktops without a battery.
   The Control Center, other panels, and notifications are provided by the base using the theme's colors: your bar only needs a button calling `nakar.show("control")`.
   Draw them yourself only if the concept requires it—and if you do, draw all of them. `entry` replaces the entire desktop
   and stops receiving base improvements; use it only when views and widgets genuinely cannot express the design.
5. Run `nakar theme test ID` after every meaningful change. It opens the theme in an isolated desktop, in light and dark mode, and prints where the screenshots are saved.
   It never touches the user's live session.
6. **Open the screenshots and inspect them.** The test knows whether QML loaded, not whether it looks good. Look for illegible text, misaligned elements, awkward gaps, and clipped
   panels. Fix and re-run.
7. Show it to the user and, if they approve, run `nakar theme use ID`. To revert: `nakar theme use tide`.

## Common pitfalls

- **Polling the system from a theme** (e.g., a `Process` reading battery level every second). The data is already in `nakar.system`, `nakar.windows`, or
  `nakar.apps`, pushed on change with zero idle cost. If something is missing, say so: it belongs in the base, not in a workaround.
- **Assuming battery, Wi-Fi, or brightness exist.** Always check `present`; desktop computers do not have them.
- **Unbounded animations.** `loops: Animation.Infinite` redraws the screen nonstop and drains the battery. Animate only
  when something happens, and disable animations when `nakar.quality` is `light`.
- **Hardcoded colors in a view.** Always read from `nakar.theme.colors`; otherwise dark mode will not update them.
- **Duplicate clocks or duplicate elements.** The template ships with a clock in the dock and a clock widget. If your bar already shows the time, remove them.
- **Guessing names** for icons, colors, or properties. `nakar theme icons` lists valid icons; everything else is in the theme guide.
- **Forgetting dark mode.** Without `dark`, night mode looks identical to day mode.
- **Covering the dock or hugging screen edges.** Use a single consistent margin as defined in the design rules.

## Boundaries

- Never modify `B/base`, built-in themes, or `/etc/nixos` to achieve an effect for a theme.
- Never use `sudo`, reboot, or log out unless explicitly asked: none of these tasks require it.
- A theme runs code with the user's permissions. If given an external theme, inspect it before activating it.
- Artwork from games, movies, or brands belongs to its owners. It is fine for personal use; never publish it.

## Useful commands

```
nakar theme list | new ID "Name" | review ID | test ID [OUTPUT] | use ID | state | neutral | icons
nakar mode light|dark|auto            nakar background FILE | nakar background theme
nakar app NAME [FILE]                   nakar machine
nakar nako "PHRASE"                     # ask Nako something: "dark mode", "remind me in 10 minutes…"
journalctl --user -u nakar-desktop -e        # desktop logs and errors
```
