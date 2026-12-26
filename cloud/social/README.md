# The cloud of Social

A small Cloudflare Worker that joins the computers of friends: a mailbox for what waits until the other one is on, and a shelf for the pieces of what is
shared. The program that talks to it is `rust/desktop/src/social`; how it is used is in [Social](../../docs/social.md).

It fits in the free plan of Cloudflare. Everything is in Durable Objects, which store up to 5 GB there and, once a limit is reached, **stop instead of
charging**. That is why the worker itself stops accepting at 4.5 GB, 2 GB per person and 50 people.

## What it can and can't see

| It sees | It can't see |
|---|---|
| Usernames, and the number Clerk gives to each account | Names, themes, photos, what's new, and the lists each one keeps |
| Who is friends with whom, how much each one stores and when | What each theme is called or what it is |

Everything travels over TLS and, inside, already shut on the computer it leaves. Each request is signed with the key of the person.

A PIN is short, so it is protected three times: the tries are limited, half of its lock comes from `PEPPER`, which is not among what is stored, and what is
kept to check it goes through that secret too. Whoever got a copy of the storage could not try PINs with it. Whoever controls the whole Cloudflare account could.

## Publishing it

    cd cloud/social
    wrangler deploy
    wrangler secret put ROOT      # opens the circle: `echo '{"root": "…"}' | nakar desktop social found`, once, for the first person
    wrangler secret put PEPPER    # long and random. If it changes, nobody's PIN works any more: they come back with their twelve words

`ISSUER` and `CLIENT`, in `wrangler.jsonc`, are the sign-in: an OAuth application of Clerk, public and with *Device authorization grant*. The computers ask for
them each time, so the sign-in can move to another address without updating anybody. With another instance of Clerk the accounts are new ones: whoever was in
stays in on their computer, where `nakar desktop social link` joins the new account; without it, on another computer there are the twelve words.

Tests: `NAKAR_BIN=… tests/desktop/social.sh` runs the worker here, with several people and a stand-in for Clerk.
