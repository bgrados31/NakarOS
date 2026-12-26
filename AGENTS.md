# NakarOS

A desktop operating system (NixOS, KWin, Quickshell, and Rust) with swappable themes. Plain, jargon-free language.

The complete guide is the skill [agents/nakaros/SKILL.md](agents/nakaros/SKILL.md): the system map and what to read for each task. The essentials:

- How it is built and where everything lives: [docs/architecture.md](docs/architecture.md).
- Creating or editing a theme: [docs/create-a-theme.md](docs/create-a-theme.md). Never touch `base/`.
- Creating or editing an app: [docs/create-an-app.md](docs/create-an-app.md). Shared pieces go in `components/`.
- **Before drawing any screen, read [docs/design-rules.md](docs/design-rules.md).** They are mandatory: a single margin and everything pixel-aligned.
- Every new user-facing string goes through `qsTr`, `t`, or `tr!` and is added to `languages/es.json`: [docs/languages.md](docs/languages.md).
- The base contract (v1) is additive-only: existing themes must keep working.
- Testing: `tests/base/run.sh`, `tests/apps/run.sh APP themes/tide OUTPUT`, and `tests/languages/run.sh`. They use virtual displays and never touch anyone's session.
- Never publish, reboot, or touch `/etc/nixos` without permission. Third-party copyrighted artwork does not belong in the repository.
- **Work in progress:** if `.work/HANDOFF.md` exists (it is local, never committed), read it first: what is being done, what comes next, and what is already known. Keep it up to date after each step.
