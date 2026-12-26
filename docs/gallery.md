# The gallery

The **Themes** app (`nakar app themes`) shows what the desktop wears: one's own themes, wallpapers, and lock screens, those of the active theme, and the ones people
share at [NakarOS-themes](https://github.com/bgrados31/NakarOS-themes). Nothing is asked of the internet until someone opens it.
What is shared only with friends is in [Social](social.md).

## Three kinds of pieces

| Kind | Its folder | Manifest |
|---|---|---|
| Theme | `~/.local/share/nakar/themes/ID/` | `theme.json`: see [Creating a theme](create-a-theme.md) |
| Wallpaper | `~/.local/share/nakar/wallpapers/ID/` | `wallpaper.json`: `api`, `name`, `day`, and, if wanted, `night`: two photos of the folder |
| Lock screen | `~/.local/share/nakar/locks/ID/` | `lock.json`: `api`, `name`, and the table below |

What a lock screen can say. Anything missing or out of range is drawn as the classic one, so **the password can always be typed**:

| Key | Value |
|---|---|
| `clock.place` | `center`, `top`, `left`, `corner` |
| `clock.size` | From 0.6 to 1.8 |
| `clock.stack` | `true`: the hours over the minutes |
| `clock.color` | `white` or `accent`, the color of the theme |
| `veil` | How much the photo is darkened, from 0 to 0.8 |
| `card` | `card` or `bare`, without a card behind the password |
| `day`, `night` | Its own photo. Without one, the wallpaper in use |

The ones that come with NakarOS are in `lock/styles/`. A lock screen never contains code, neither here nor in the gallery. Only a theme can bring one with
code, inside it: see [The lock screen](create-a-theme.md#the-lock-screen).

## Commands

    nakar desktop gallery list [--refresh]          # what is published; the last list is kept for when there is no internet
    nakar desktop gallery local                     # wallpapers and lock screens on this computer
    nakar desktop gallery get KIND ID               # theme, wallpaper, or lock
    echo '{"name": "Calm", "day": "/home/ana/a.jpg"}' | nakar desktop gallery create wallpaper
    nakar desktop gallery lock nakar:poster         # or the ID of one's own, or theme:STYLE for one of the active theme
    nakar desktop login-face [show|on|off]          # whether the theme also draws the sign-in screen
    nakar background set:ID                         # a wallpaper with its day and its night
    nakar desktop gallery export KIND ID FILE.zip
    nakar desktop gallery import FILE
    echo '{"author": "Ana", "about": "Soft colors"}' | nakar desktop gallery publish KIND ID

`publish` sends nothing: it leaves a `.zip` in Downloads, with the photos free of notes about where they were taken, and answers with the page where the person uploads it.

## What is checked

- The gallery turns down whatever has code until a person reads it, and anything it does not know.
- This computer checks again the size, the fingerprint, and the contents. If something published as “only images” brings code, it is not opened.
- When opening any file: no names that climb out of the folder, no links, no more than it can hold.
- What is replaced or deleted goes to the trash.

`NAKAR_GALLERY` (`https://…` or `file://…`) points to another gallery, for example one's own while testing it.
