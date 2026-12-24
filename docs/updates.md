# Versions and updates

NakarOS is published in versions: `0.1.0`, `0.2.0`… Each computer looks once a day for a newer one and **says so without downloading anything**. The person decides when to put it on; it is prepared while they keep working and takes effect at the next restart. If something fails, everything stays as it was, and any earlier version can be started again from Settings or from the boot menu.

## What the person sees

- **Nako** says there is a new version and what it brings, with a button to put it on. If the version changes something important, it only offers to look at it first. Put off, it is mentioned again after three days. Without Nako, or when it is busy for a long time, it arrives as a notification. It can be turned off in Settings › Mascot.
- **Settings › Updates** shows the version there is, the new one with everything that changes since then, the progress and what each version brought. When a version has something to know beforehand, it is read and accepted before starting.

## Publishing a version

1. Change the number in `VERSION`. The last number is for fixes, the middle one for new things.
2. Write `releases/NUMBER.json`: what changes, in every language of `languages/` and in words anyone understands.

   ```json
   {
    "version": "0.2.0",
    "date": "2027-01-20",
    "important": true,
    "text": {
     "en": {
      "summary": "One sentence. Nako says it out loud.",
      "attention": ["What to know before saying yes"],
      "new": ["…"], "better": ["…"], "fixed": ["…"]
     },
     "es": { "…": "…" }
    }
   }
   ```

   `important` is for what the person would want to know **before**: something they use goes away or works differently, something has to be set up again, or going back would not be complete. It needs at least one line in `attention`. If everything is important, nothing is.
3. Try it (below), commit and push to `main`.
4. `scripts/release.sh FOLDER --publish`

The script checks the notes, prepares the files and creates the release on GitHub. Every published version has three:

| File | What it is |
| --- | --- |
| `release.json` | Number, what every version changed, the exact nixpkgs it was tried on, and the checksums of the other two |
| `sources.tar.gz` | The same sources the installer leaves in `/etc/nixos/nakaros` |
| `pieces.tar` | NakarOS's own programs, already made, so **no computer compiles them** |

Computers always read the latest release, so skipping versions is fine: they see everything that changed since theirs.

## How it works

`nakar update` (`rust/update`) does the work, started by the services in `nix/update.nix`:

- `nakar-look` downloads only `release.json` and leaves the answer in `/run/nakar/update.json`, which Nako and Settings watch.
- `nakar-update` downloads the other two, checks them against their checksums, changes `/etc/nixos/nakaros` and the nixpkgs channel, and builds the new system with the pieces at hand. The rest comes signed from the official NixOS store. If anything fails, sources and channel go back to what they were.
- If a newer and important version came out between seeing the news and saying yes, it is shown again instead of being installed.

What the person has in `/etc/nixos/configuration.nix` is never touched.

## Trying one before publishing it

`scripts/release.sh FOLDER` without `--publish` leaves the files in the folder. `NAKAR_RELEASES` tells `nakar update` to read them from there:

```sh
sudo NAKAR_RELEASES=file:///path/to/FOLDER nakar update look
sudo NAKAR_RELEASES=file:///path/to/FOLDER nakar update search
```

`tests/installer/run.sh OUTPUT update` does it whole in a virtual computer: installs the current version, updates to an invented one, restarts, and goes back.
