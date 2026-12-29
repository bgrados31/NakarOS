# The installer

The live disc opens it on its own. It is a NakarOS app like any other (`apps/installer`), and the work is done by `nakar installer` (`rust/installer`), as administrator.

## Starting the disc

1. Turn the computer on pressing the key for its boot menu: usually F12, F9, or Esc; F2 or Del to enter its settings.
2. If it says the disc is not trusted, or goes back to Windows without a word, **Secure Boot** is on. In the computer's settings, look for it under *Security* or *Boot*, set it to *Disabled*, save, and start again. On some computers (Acer among them) the option stays grey until a supervisor password is set there; it can be removed afterwards.
3. If Windows encrypts its disk with BitLocker, keep its recovery key at hand before changing this: Windows will ask for it once. Settings › Privacy and security › Device encryption in Windows says whether it does.

Windows works the same with Secure Boot off; a few games with anti-cheat ask for it. The disc and the installed system are not signed yet, so it has to stay off.

## What it asks

One decision per screen, on a single scene that fills it: a pearl that becomes whatever is being chosen (`apps/installer/pearl/pearl.frag`), with Nako living on it.

| Step | What it is for |
|---|---|
| Language | A wheel with every language in `languages/`. English until another is chosen |
| Region | A globe to turn, or a search. It gives the clock, the way of writing dates, and the keyboard |
| Keyboard | All the ones XKB knows, with their variants. What is typed is written by the compositor with the chosen one: if it is right here, it is right |
| Internet | Optional |
| Drivers | What the computer has and what it lacks. Only NVIDIA is ever asked about |
| Graphics | Only with two cards |
| Programs | From Flathub (`apps/installer/Shop.js`), into the person's own account, as the Store would |
| Disk | Below |
| Account | Name, password, what the computer is called, and a color |
| Summary | One tile for each step: pressing it goes there and comes straight back |

Everything has a sensible answer already chosen, except anything that erases: that one is always for the person to choose, and it asks again before starting. Until **Install** is pressed, nothing is written.
The color is the person's own: their picture is the pearl with their letter until they put a photo, and their Nako is born with it (`rust/installer/src/own.rs`).

| Way | What happens |
|---|---|
| Next to Windows | Windows gives up room, or unused space is taken if there is enough. Its files and its start-up stay. The border is dragged on the pearl |
| The whole disk | Everything on it |
| Replace | NakarOS takes the place of one system: with several, each is offered by its name. If that system has a start-up partition or a swap nobody else uses, they leave with it. Offered when something else would stay |
| My way | The disk is shared out by hand on a strip: what is there can leave, and in the empty room go the system, the files, the start-up, the boot menu, the memory reserve and a folder for everybody (`/data`), each with its size and its format (ext4, Btrfs or XFS). What is not touched stays |

Windows is left alone, saying why and what to do about it, when it is half turned off (hibernated or with fast start-up), locked with BitLocker, or in need of a check. **Protect the disk** encrypts the system (LUKS2) with the person's password; it is not offered in **My way**, where it would only cover one of the spaces.

The sums of **My way** are in `apps/installer/Share.js`, and `own` in `rust/installer/src/plan.rs` checks them all again before writing.

## The computer

`nakar installer computer` recognizes the model, the processor, the memory, the graphics cards, and whether Wi-Fi, sound, Bluetooth, and the camera have a driver.

- **Intel and AMD** need nothing: their drivers come with the system.
- **NVIDIA**: its own driver is recommended. It cannot travel on the disc, so it is downloaded while installing; without a connection, or if it fails, the system is installed with the open-source one and Settings › Displays offers it later.
- **Two cards**: by default on a laptop the desktop uses the one that spends less, and games ask for the powerful one (`nakar run --strong`; also in each app's menu). The other choice is the powerful one for everything, the default on a desktop computer. It is kept in `/var/lib/nakar/graphics`, and each person can change it in Settings. If the desktop does not start that way, the next session goes back on its own.

## How it works

1. `nakar installer disks` looks without writing anything. Each disk carries a seal: if it changes before installing, it refuses.
2. `nakar installer install` reads the answers from its input, never from its arguments, so the password is not seen by anyone.
3. In this order: Windows' file system, its partition, the new partitions, the configuration, the copy (`nixos-install`), and the boot menu. Stopping halfway leaves Windows whole.
4. It writes how far along it is in `/run/nakar/installer.json`. Closing the window does not stop it, and opening it again returns to where it was.

The log is `/run/nakar/installer.log`, and stays on the installed system in `/var/log/nakar-installer.log`.

It only runs on the disc: on any other system it refuses, whoever asks.

**No connection is needed.** `installer/model.nix` describes a computer as the installer would leave it, and the disc carries everything it takes to build it. If you add something to `nix/nakaros.nix`, it is included on its own. The programs and the NVIDIA driver are the only things that are downloaded; what could not be is told at the end, and the system is installed just the same.

## Trying it

```sh
tests/apps/run.sh installer themes/tide OUTPUT    # the screens, with made-up disks and computers
tests/installer/run.sh OUTPUT                     # real installations in virtual machines, without a connection, and starting them afterwards
```

The second one takes a few minutes and up to 9 GB for each case: `look`, `beside`, `erase`, `replace`, `other`, `own`, `tight`, `old`. `update` tries going to a newer version ([updates](updates.md)). Neither touches this computer.
