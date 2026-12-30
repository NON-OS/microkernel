# Using NONOS

The guide for a person who uses NONOS every day: what each part of the desktop does, what is kept when the machine powers off, and where each program stops.

## Read this first

- NONOS forgets by default. Unless it was installed to a disk, everything you make lives in memory and is gone at power off. Even an installed system keeps only some things; [Files](files.md) lists them.
- Apps are [capsules](../overview/glossary-boot-root-record.md#capsule), each with its own short list of capabilities. A window that hangs cannot take the desktop with it: `Ctrl+Alt+Esc` always brings Processes forward, where you can end it.
- The browser, Music downloads and the `curl` of the Terminal and `git` leave through the default network chosen at setup or in Settings: the Nym mixnet, Tor, or Direct. A route that cannot carry a request fails it and never falls back to another. Two things do not simply follow it: the wallet never goes direct, and Qwen model and Linux package downloads take Tor unless you ask for one model download to go direct. [Privacy networks](privacy-network.md) has the whole table.
- The power key, or Power Off in the desktop menu, asks `Power off and wipe memory?` and then turns the machine off after wiping memory. Holding the power button four seconds still forces it off, and that skips the shutdown wipe ([Device secrets and keys](../security/device-secrets-and-keys-storage.md#wiped-at-shutdown-and-reboot)).

## The pages

| Page | Read it to |
|---|---|
| [The desktop](desktop.md) | work the menu bar and windows, open apps, copy and paste between apps, and see which apps ship |
| [Everyday apps](apps.md) | use Editor, Calculator and Processes, and learn what each keeps |
| [Terminal](terminal.md) | use the shell: tabs, pipes, jobs, every built-in command, and git |
| [The exposure map](audit.md) | see which capsule can reach the network, storage or devices, and on whose signature |
| [Command-line tools](command-line-tools.md) | run `grex`, `jsonxf`, `tokei`, `rg` and the other five tools that ship, and give them files |
| [Files](files.md) | find your files, and learn exactly what survives a reboot |
| [Little memory](small-memory.md) | what starts and what waits to be opened on a machine with under 2 GiB free |
| [Settings](settings.md) | see every Settings panel and what each row changes |
| [Keyboard layouts](keyboard-layouts.md) | choose a layout at first boot and switch it while you type |
| [Sound and media](audio.md) | play music and video, set the volume, and learn why a machine may be silent |
| [Media formats](media-formats.md) | which image, audio and video formats each app opens |
| [Wi-Fi and networking](wifi-and-networking.md) | join a wireless network and read the network status |
| [Privacy networks](privacy-network.md) | choose between Nym, Tor and Direct |
| [The Browser](browser.md) | open pages and search, switch a window network, and see what a site learns |
| [Linux programs](linux-programs.md) | run `sh`, `python3`, `sqlite3` and the other Linux tools |
| [Programming languages](languages.md) | install C, C++, Python, JavaScript, Go or Rust from the Marketplace and run it in the Terminal |
| [Run a program in a box](linux-box.md) | run a program you do not trust in a sealed box, and read what it tried |
| [Build an app on this machine](build-an-app.md) | start a Rust app with `nonos dev new`, build it here, run it with only what it needs, grant it more, and publish it to the Agora |
| [Local model](local-ai.md) | chat with the Qwen model on this machine, offline, and pick its tier |
| [Build software with local agents](agents.md) | give a prompt and its tests, approve the tests once, and let local models build, test, review and ship it |
| [Privacy apps](privacy-apps.md) | install the privacy apps from the Marketplace, and learn what each protects and what it does not |
| [Monero wallet](monero.md) | make or restore a Monero wallet, choose its node, and keep its seed |
| [SimpleX Chat](simplex.md) | message with no user identifiers: a profile, a contact, where messages are kept, who asks before a yes, a phone on the other side, half the screen |
| [DarkFi](darkfi.md) | install the software-rendered chat app of DarkFi, DarkIRC, its wallet and a local dev chain, and how they reach their peers over Tor |
| [Marketplace](marketplace.md) | install Qwen tiers and Linux packages, or a signed `.nonos` package file |
| [Wallet](wallet.md) | hold keys and make payments |

## A first hour

1. In the Terminal that opens at login, type the name of an app, such as `calculator`, to open it ([`userland/capsule_terminal/src/command/builtin/nox/open_name.rs:32-36`](../../userland/capsule_terminal/src/command/builtin/nox/open_name.rs#L32-L36 "named")). See [Opening apps](desktop.md#opening-apps).
2. Open Settings from the `Go` menu of the menu bar and look at Privacy. `Keep data across reboots` tells you whether this machine keeps anything at all past this boot.
3. Join a network on the Wi-Fi panel of Settings, then check the `Default network` row on the Network panel.
4. Back in the Terminal, which `Ctrl+Alt+T` brings forward, type `help`. Then try `help keys` and `help shell`.
5. Type `proofs` in the Terminal. The window says in one sentence whether this machine runs a proven kernel and only release programs, and each line under it opens the check behind it.

## If something does not work

- An app that does not open says why in a notice, for example `did not open: no window in 30 s`.
- A silent machine says why in Settings, Sound. See [Sound and media](audio.md#when-nothing-plays).
- For boot problems and hardware, see [Troubleshooting](../install/troubleshooting.md) and the [support matrix](../hardware/MATRIX.md).

## Where this comes from

The source behind the facts above, at the commit in the footer.

- Read this first
  - A route fails rather than fall back, for the traffic that goes through `nonos_route_link`: [`userland/policy_proto/src/route.rs:19-25`](../../userland/policy_proto/src/route.rs#L19-L25 "nonos_route_link").
  - The wallet never goes direct, and install downloads take Tor: `for_wallet` and `for_installs` in [`userland/nonos_route_link/src/chosen.rs:46-54`](../../userland/nonos_route_link/src/chosen.rs#L46-L54 "for_installs").

## See also

- [Install NONOS](../install/README.md)
- [First boot](../install/first-boot.md)
- [What NONOS is](../overview/README.md)
- [Hardware support matrix](../hardware/MATRIX.md)
- [Report a machine](../hardware/report.md)
