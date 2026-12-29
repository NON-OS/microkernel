# SimpleX Chat

First draft, 2026-10-27. SimpleX Chat is a messenger with no user identifiers: no phone number, no account name and no ID that a server can tie your contacts together by. On NØNOS it comes in two parts:

- **The NØNOS SimpleX app** is a native window app, with no network of its own.
- **SimpleX Chat core** is the `simplex-chat` v7.0.3 program of SimpleX itself. It runs in a Linux box with no window, and the app drives it over its local API.

**Listed now: the terminal client.** `linux.kali.nonos-simplex-chat`, "SimpleX Chat (terminal)", is in the Marketplace today. It is the same `simplex-chat` v7.0.3 release binary, run as the terminal chat of SimpleX itself, in the box TTY FILES_HOME NET_ANON. How to install it is [below](#install-it-now). *host-tested* (the listing and its content)

The core, for the app, is meant to be listed in one of two ways:

- **Primary.** `linux.nonos-simplex-chat`: one static (musl) program, built from the SimpleX source at the v7.0.3 release commit on the machine of the project, and pinned by BLAKE3. *design* (the build is in progress)
- **Fallback.** The glibc release binary SimpleX publishes, with the Debian libraries it needs, in the box FILES_HOME NET_ANON NET_LISTEN_LO. The same binary is listed as the terminal client above, under the id `linux.kali.nonos-simplex-chat`, and as the core of the app, `linux.kali.nonos-simplex-core`, in the box FILES_HOME NET_ANON, serving the app on port 5225. The rest of the "What you install" section describes this binary.

Each claim is marked with how far it has been checked, as in [Privacy apps](privacy-apps.md): **booted**, **host-tested** or **design**. Nothing on this page is booted yet.

## Install it now

In the Linux tab of the Marketplace, choose "SimpleX Chat (terminal)" and install it. From the Terminal:

```
market install linux.kali.nonos-simplex-chat
```

It installs into the tree of the Debian family, with its nine pinned libraries (below). Then open it from the Marketplace (`o`). It runs in the Terminal, as the SimpleX terminal chat: you type `/c` to connect, `@name message` to send, and `/help` for the rest. *design* (not booted)

**The first run.** It has no profile yet, so it needs a display name. It asks for one at the prompt (`display name:`), or you start it with `--user-display-name <name>` to skip the question. The options of the listing itself are only those of its network (below). *design*

**When setup chose only NØNOS software.** The core is software installed here, so it does not run, and the SimpleX window says so. On a computer that keeps the answers of setup, open Settings, then Security, and press `Ask about installed software at the next start`. At the next start setup asks that one question; choose `Also software installed here`, and SimpleX then starts by itself. A computer that keeps nothing asks the question at every start. *host-tested*

**Its network.** It starts with `--socks-proxy=127.0.0.1:9050 --host-mode=public`, the options of the listing, so it reaches its relays as the SimpleX window does. An option you give of the same name replaces the listed one. See [How it reaches SimpleX servers](#how-it-reaches-simplex-servers).

**On a development boot.** The content is served by the host relay, `tools/nonos-mirror-relay --content <dir>`, where `<dir>` holds `de9dbf3a….tar`, the content tar `tools/nonos-source-asset … --package-out <dir>` writes ([the development mirror](../build/dev-mirror.md)). **On a release image.** The 0.9.3 release lists it from the NØNOS package mirror, `http://mirror.nonos.software/linux/<blake3>.tar`, plain HTTP fetched over the Anyone network that release joined, and over Tor in images built since. The signature of the listing pins the BLAKE3 of the content, so the transport adds no trust. *host-tested* (the mirror serves the pinned bytes)

## What you install

- **The binary.** `simplex-chat-ubuntu-22_04-x86_64` from the SimpleX v7.0.3 release. It is pinned by sha256 `5afb1d25…2e77` and by BLAKE3. That sha256 is the one the SimpleX `_sha256sums` gives it, and that file is signed by the SimpleX release key `BBDF 7BDA D154 8B16 836A F5B9 D53B DFD1 53C3 66BA` ([the catalogue](../userland/marketplace-catalogue-from-source.md#the-release-binary-of-upstream)). *host-tested*
- **Its libraries.** It is built for glibc, so it runs in the tree of the Debian family. It brings nine pinned Kali packages, each held to its SHA-256: libc6, libgcc-s1, gcc-16-base, libc-gconv-modules-extra, libgmp10, libssl3t64, libzstd1, zlib1g and openssl-provider-legacy. *host-tested* (the closure and the libraries the binary names); *design* (the install on a device)
- **Its box.** The terminal listing gets a terminal (TTY), its own home (FILES_HOME) and outbound streams over the anonymity network only (NET_ANON). The core, for the app, would trade the terminal for a listener on its own loopback (NET_LISTEN_LO). Neither gets a window or any of your other files. *host-tested* (the policy of the listing); *design* (the run)

## Create a profile

The first time it starts, the core has no profile. The app starts it with `--user-display-name <name>`, so it creates one without asking. Without a terminal it cannot ask. *design*

- **The display name.** Your contacts see it when you connect. It stays on this machine, and you can change it later (`/_profile`).
- **Profiles.** A profile has no identifier a server sees: each contact is reached through queues of its own.
- **Bots.** If you run the core yourself, `--create-bot-display-name` makes a bot profile instead. That is the SimpleX [bot API](https://github.com/simplex-chat/simplex-chat/blob/stable/bots/README.md).

## Connect to a contact

There are two ways. Either way the link goes to the other person by some other channel: show it as a QR code, or send it on a channel you already trust.

- **You invite.** The app asks the core for a one-time invitation, `/_connect <userId>`, and shows you the link.
- **They invite.** You paste their link, and the app sends `/connect <link>`. The core answers `sentConfirmation` for a one-time link, or `sentInvitation` for an address.

While no chat is open, the window shows the ways to begin as three rows where the message field would be: **Invite someone with a one-time link** (Ctrl+N), **Show your address** (Ctrl+D) and **Paste a link someone gave you** (Ctrl+L). Press a row, or its key. With no chat open there is no one to write to, so no message field is shown. A line you start with `/` is still taken, as a command.

When both sides have joined, the core reports `contactConnected`. After that, messages go both ways (`/_send`, and `newChatItems` as they arrive). A long-term address (`/_address <userId>`) lets people ask to connect with you more than once. You accept each one (`receivedContactRequest`, then `/_accept`). *design*

## With a phone on the other side

What a person sees when the other side is the SimpleX Chat app on their own phone. The phone side comes from SimpleX's own guide ([making connections](https://simplex.chat/docs/guide/making-connections.html), [sending messages](https://simplex.chat/docs/guide/send-messages.html), the [FAQ](https://simplex.chat/faq/)). *design* (not walked with a phone yet)

- **You invite the phone.** Press Ctrl+N. The window shows a one-time invitation as a QR code with the whole link under it. On the phone, press the pencil button, then **Scan / Paste link** (on Android **Paste link / Scan**), and point the camera at the code. The phone shows your name and asks to **Connect**. A one-time link works once, for one person.
- **The phone invites you.** On the phone, press the pencil button and **Create 1-time link**, then send the link to yourself by a channel you trust. In the window, press Ctrl+L, paste it with Ctrl+V and press Enter. `/connect <link>` on the message line does the same, and says so when what follows is not a link. Recent phone apps make short links, such as `https://smp6.simplex.im/a#…` or `…/i#…`. The window takes those as well as the long `https://simplex.chat/…` and `simplex:/…` forms.
- **Addresses.** Your address (Ctrl+D) is for anyone. On the phone it is under the profile picture, **Your SimpleX address**. Someone who connects through an address waits until its owner accepts. Here that is Ctrl+A, or `/accept`. A phone accepts in its own chat list, unless it is set to accept by itself.
- **Waiting.** After you connect, the window says it is connecting over Tor and that the chat appears once their app is online, or, for an address, once they accept. A phone that is off or asleep only answers when it is opened.
- **Delivery.** Under a message you sent, `sent` means a relay has it: one check mark on the phone. `delivered` means it is on their device: two check marks. A phone can turn delivery receipts off for you, so `delivered` may never come although the message arrived. `not sent yet, trying again` means the relay or the contact is away and the core keeps trying. `not sent` means it was refused.
- **Files.** `/attach` sends a file you pick in Files; `/file <name>` sends one already in the core's files folder. A received file is offered in the chat: `/saveas` saves it where you pick in Files, and `/save` keeps it in the core's folder. A phone sends files of up to 1 GB, but a kept home here holds 16 MiB (below), so save large files with `/saveas`. A phone's file can be received only for two days after it was sent.
- **Disappearing messages.** The phone turns them on in the contact's preferences, under **Disappearing messages**. The window then marks the chat and the message line says the messages disappear after their set time. On the sender's device the time counts from sending, and on the other device from reading.
- **Calls.** The phone shows a call button for a contact by default. The window takes no audio or video call, and a call from the phone shows in the chat as words saying so. Ask the person to write instead.
- **Incognito.** A phone that connects incognito shows you a random name made for this one connection, not its owner's name.

## Where your messages are

- **The database.** The core keeps everything in two SQLite files in its home: `/root/.simplex/simplex_v1_chat.db`, the profile, contacts and messages, and `/root/.simplex/simplex_v1_agent.db`, the connection keys. These are the simplex-chat defaults (`-d` changes the prefix). *design*
- **Files.** Files you receive go where the app tells the core (`--files-folder`). By default that is inside the same home. *design*
- **Who can read it.** No other Linux program sees this home. The files are not encrypted by SimpleX unless a database passphrase is set (the SimpleX option `--key`, or the setting of the app itself). The home itself is on the NØNOS sealed volume only when it is kept (below).

## A live session or a kept home

- **Live, the default.** A home lasts until the machine powers off. Turn it off and the profile, contacts and messages are gone, and so are the keys: nobody can read them later, including you. *booted* for homes in general (age and git, [Privacy apps](privacy-apps.md)); *design* for SimpleX.
- **Kept.** Type `/keep` in the SimpleX window. On a machine installed to disk the home is then kept across reboots, sealed under this machine key (kept homes), and the header says `saved` once a save is whole. A boot that keeps nothing cannot keep it, and the window says so and what to do. `/forget` asks first, then takes the kept home off the disk. *host-tested*
- **The size limit.** On 2026-12-20 a kept home holds 16 MiB and 128 names ([`home.rs:32-34`](../../userland/capsule_linux/src/linux/file/system/declared/home.rs#L32-L34 "HOME_NAMES")); only the Monero and Telegram homes are allowed 64 MiB ([`home_listings.rs:76-77`](../../userland/capsule_linux/src/linux/app/home_listings.rs#L76-L77 "LARGER")). A busy profile, or received files, can pass that. Keep files out of the home, or expect the app to say when the home is full. *design*

The window says which one you have: the name screen, before the profile is made, says the session is live and how to keep it, and the header says `live` or `saved` after.

## How it reaches SimpleX servers

Messages travel through SMP relays. The core never connects to one directly.

- **Tor or Nym only.** NET_ANON is the only network the box has. Its streams leave over Tor, or over Nym when that is the network chosen, never directly, and a failure on one never falls back to another. A name it looks up travels to the exit, and only the exit resolves it ([Privacy apps](privacy-apps.md#what-every-networked-app-here-shares)). *design*
- **The protections of SimpleX itself still apply.** Message routing through a proxy (`--smp-proxy`) means your relay does not learn whose relay you send to. Each queue is end-to-end encrypted.

**Through the SOCKS endpoint.** The SimpleX window first command to the core is `/network socks=on host-mode=public timeout=15`. The core then reaches each relay through the SOCKS endpoint every NET_ANON box has at `127.0.0.1:9050`, which carries the stream over Tor by name.

- **Public names, not `.onion`.** `socks=on` alone makes the core pick the `.onion` host of each preset relay. Those are Tor onion services, which no exit reaches and which the Nym mixnet cannot reach at all, so `host-mode=public` keeps the public name of the relay, which either network reaches.
- **Port 443 for preset relays.** simplex-chat v7.0.3 dials a relay under `simplex.im` or `simplexonflux.com` that names no port on 443 (`smp-web-port-servers=preset`, its default). Every exit drawn for the web takes 443, so messaging through preset relays does not need an exit that lets 5223 out. A relay named with its own port, or one outside those domains, is still dialled on that port, 5223 for most.
- **A port no exit takes fails at once.** If no exit in the consensus lets the port of a relay out, the connect is refused at once with network unreachable, and the window shows the error of the core. It does not wait 45 s.
- **Credentials.** The core sends a SOCKS username and password (RFC 1929) to ask for a separate circuit per profile and per connection. The endpoint takes them and lets them go: they choose no circuit and are not kept or logged. net.anon still spreads streams over its circuits.
- **timeout=15** is the TCP timeout simplex-chat itself uses with a SOCKS proxy.

The terminal listing (`linux.kali.nonos-simplex-chat`) is told the same by its listed options, `--socks-proxy=127.0.0.1:9050 --host-mode=public`, signed in the policy of its release; with a SOCKS proxy simplex-chat takes 15 s as its TCP timeout itself. Started without them, as before, it looked the name of each relay up itself, which no guest can, and `/c` failed with `Temporary failure in name resolution` (seen on a development boot). *host-tested* (the SOCKS of the endpoint, the command of the window and the options of the listing); *design*: a message sent on a device.

## What the core does not do

- **No window.** The app is the window, and the core has no display.
- **Its API belongs to the app alone.** The WebSocket API of the core has no authentication of its own. It listens only on the loopback of its box, which no other box or capsule can reach today. A design that lets exactly the SimpleX app reach it, and nothing else, exists and is not in this release. *design*
- **No clear net.** See above.
