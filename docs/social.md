# Social

What is done with friends, in **Themes › Social**. Today: sharing themes, wallpapers, and lock screens with the people one chooses, and being told when they
improve. Unlike [the gallery](gallery.md), nobody else sees them.

## Coming in

With Google or GitHub, a username, and a PIN. Google and GitHub only say whose account it is; they can't open anything. On another computer, or after
reinstalling, signing in and writing the PIN brings back the friends and what is shared. Whoever forgets the PIN has twelve words that do the same.

Only one computer at a time: coming in on another one takes its place.

A person can share once **somebody who is already in accepts them**. They find each other by username (`@ana`) or with an invitation, a code that works once
for one day.

## How it is protected

- Everything leaves the computer already encrypted and is only opened on the friend's. The cloud keeps pieces it can't read: [what it does see](../cloud/social/README.md).
- Each thing shared has its own key, handed to each friend apart. Whoever is taken out stops receiving; what they already got stays with them.
- What arrives is checked whole. If something changed on the way, it isn't opened.
- An invitation carries the key of who sends it. Adding somebody by username trusts the cloud to say who has that name.
- The key is in `~/.config/nakar/social/`, only readable by its owner. Encrypting the disk protects it if the computer is lost.

## Versions

Sharing again something that changed makes a new version. Friends get a notification with what is new, and choose: *Update*, look at it first, or let what that
friend shares come in on its own. The last three versions stay, to go back. Only what changed travels.

## Commands

    nakar desktop social enter                      # prints the page and the code, and waits
    echo '{"name": "Ana", "user": "ana", "pin": "…"}' | nakar desktop social create
    echo '{"pin": "…"}' | nakar desktop social open         # on another computer; or `restore`, with {"words": "…"}
    nakar desktop social list|look                  # what is known; `look` asks the cloud
    nakar desktop social invite                     # a code to send
    echo '{"whom": "@ana"}' | nakar desktop social join     # or the code
    nakar desktop social welcome|remove FRIEND
    nakar desktop social auto FRIEND on|off
    echo '{"to": ["FRIEND"], "notes": "Darker"}' | nakar desktop social share KIND ID
    nakar desktop social unshare KIND ID
    nakar desktop social get FRIEND KIND ID [VERSION]
    nakar desktop social pin|rename|words|here|leave
    nakar desktop social link                       # sign in with another account from now on, being the same person

`nakar-social.service` runs `nakar desktop social listen` for whoever is in: it keeps one line open and does nothing until something arrives.
