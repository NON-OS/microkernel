# Marketplace

What the Marketplace and the Terminal command `market` can install on NONOS, how a listing is checked before anything is installed, what needs a network, and how to install a signed `.nonos` package file without the Marketplace.

## Parts

- [How a listing is checked before it installs](marketplace-checks.md)
- [Install a package file](marketplace-install-a-package-file.md)
- [Where this comes from](marketplace-sources.md)

## What you can install

| Tab | What it lists | In this release |
|---|---|---|
| `Models` | The Qwen tiers | 20 tiers. Installing one puts its model files on the [data volume](../overview/glossary-claim-epoch.md#data-volume); the chat program is part of the image. See [Local AI](local-ai.md). |
| `Linux` | Linux apps the signed catalogue lists | The apps of the catalogue from Alpine (editors, git, age, minisign, Monero, KeePassXC, Telegram, zathura and more; `docs/userland/marketplace-catalogue.md`). 25 come from Alpine and six are built from source or pinned: the SimpleX Chat terminal client and its core, and the DarkFi `drk`, `darkirc`, `darkfid` and chat app. The six list only on an image built with a NONOS package mirror. Two more are app images, an app with its whole closure: LibreOffice and Telegram Desktop ([App images](../market/app-images.md)). |
| `NØNOS` | NØNOS apps | None. NONOS apps ship in the image, so the catalogue lists none and the tab says `this catalogue lists no NØNOS apps`. A NONOS app from elsewhere comes as a package file; see [Install a package file](marketplace-install-a-package-file.md). |
| `Community` | Apps from other publishers | None yet: `this catalogue lists no community apps yet`. |
| `All` | Everything above | |

Only listings whose id starts with `linux.` can be installed; selecting anything else says `part of this system: start it from the dock` ([`userland/capsule_app_store/src/store/asked_label.rs:33`](../../userland/capsule_app_store/src/store/asked_label.rs#L33 "InImage")), though no image has a dock ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")); type its name in a Terminal instead. The id of a Qwen tier is `linux.qwen-` and the tier word, for example `linux.qwen-small` or `linux.qwen-qwen3-0.6b`.

The head says how many listings the tab and the search match, as `N listed`. A Qwen tier that needs more memory than this machine has is counted there but shown as no card; one line under the list says how many, `N larger tiers need more memory than this machine has` (`userland/capsule_app_store/src/store/tier_fit.rs`).

The catalogue is signed with the marketplace operator key. The flake build behind `make` embeds the signed index and model catalogue committed under `nonos-data/market/` and `nonos-data/models/`, and both are in the tree at this release; the index lists the Qwen tiers. A seal without the operator key leaves those files as they are. Only a build with no such file embeds an empty catalogue, which the market reads as no catalogue at all, and then every tab is empty.

Nothing costs money. A payment [capsule](../overview/glossary-boot-root-record.md#capsule) is in the tree and has build rules, but no kernel profile embeds it, so no image carries it.

## Programs with a window

Nine of the 33 Linux listings have a box that grants `WAYLAND`: swayimg, Telegram Desktop, KeePassXC, foot, mpv, zathura, the DarkFi chat app, and the app images of LibreOffice and Telegram Desktop. Each opens in its own window inside the NØNOS frame, with a title bar, and gets no other right from that. The rest run in the Terminal. [Linux programs](linux-programs.md#programs-with-a-window) says how a window is drawn and what it can reach.

## Use the Marketplace window

Open `Marketplace` by typing `marketplace` in a Terminal ([`userland/capsule_terminal/src/command/builtin/nox/open_name.rs:32-36`](../../userland/capsule_terminal/src/command/builtin/nox/open_name.rs#L32-L36 "named")); the app list of setup calls it `App store`. The window asks the market for its catalogue, then for the details of each listing one at a time, the selected one first.

| Key | What it does |
|---|---|
| Up, Down, Page Up, Page Down, Home, End | Move through the list. |
| Left and Right | Change tab. |
| `/` | Search, descriptions included. |
| Enter | The next sensible step: install, wait, or open. A program with a window opens in it; a terminal program, and an app built on this machine, starts in the Terminal, and the card names the command it types there, `linux <name>`. |
| `o` | Open an installed listing. |
| `u` | Uninstall. |
| `d` | Install a Qwen tier with its model downloaded directly. |
| `r` | Reload the catalogue. |
| `w` | Write a review of the selected app, once it is installed here. |
| `t` | Stop trusting the developer key of the selected listing. |

The card of the selected listing shows its publisher, version, description and each install gate as a sentence, green when the gate passes and red when it fails.

## Use the Terminal

```
market list
market info linux.qwen-small
market install linux.qwen-small
market uninstall linux.qwen-small
```

Not tested in this release.

`market list` prints as pacman prints a search: a `:: 12 listings` heading, then a row a listing, `linux/git  Git  [installed]`, the names lined up and the standing in brackets, green when installed, cyan when ready to install, yellow while installing or uninstalling, red when the last try failed and dim when it cannot install here; sent to a file it is the same words with no colour (`row` in `userland/capsule_terminal/src/command/builtin/market/list_row.rs`). `market` asks the same market service as the window, `market.index`, and takes these four forms. `market install` refuses any id that does not start with `linux.`: `NØNOS capsules come with the image`. When the market says a listing cannot install, it prints each gate that fails. After `install`, `market info <id>` shows how the install goes.

## What needs a network

- Browsing the catalogue does not. It is on the machine.
- Installing a Qwen tier does, unless it is `qwen3-0.6b` on a release stick that carries it. The download goes over Tor, through its client `net.anon`, whatever the default network is, and waits up to three minutes for Tor to build its first circuit. The card says the path before you install.
- Installing a Linux package does too, also over Tor, and the exit resolves the name of the mirror. A mirror named by a private address on your own network is dialled directly.
- `d` downloads a tier directly instead, for that install only. The card offers it when a download through an anonymity network would be large, and after one stopped because the network or its exits did not answer. A direct download is faster, and the mirror sees this machine address.

See [Privacy networks](privacy-network.md).

## Where installs are kept

- A Linux package is held in memory until restart, on every boot: `Installed for this session, held in memory until restart. Enter opens it`.
- The model of a Qwen tier is kept on the data volume: on the disk of an installed NONOS, or in memory on a live boot, gone at power off.

## When an install stops

The window and `market info` give the reason in words, and offer Retry only when asking again could help. Among them:

| Reason | Retry |
|---|---|
| `A live boot with no NONOS disk at all has nowhere to hold a model. Install NONOS: Install is in the dock`; no image has a dock, see [Opening apps](desktop.md#opening-apps) | No |
| `The data volume is locked; unlock it, then retry` | Yes |
| `No network to download the model over: the chosen one is not running` | Yes |
| `No signed model catalogue on this system lists it` | No |
| `The model did not match its pinned SHA-256, so none of it was kept` | Yes |
| `The model did not finish downloading; retry to go on from there` | Yes |
| `This machine has too little memory to run it; choose a smaller tier` | No |
| `This boot runs no network (Air-Gapped, Safe Mode or Recovery), and a model is downloaded or taken off the data volume only on a boot that does` | No |
| `Tor did not build a circuit within 3 minutes; retry, or press d to download direct (the mirror sees this machine's address)` | Yes |
| `This system has no mirror for it` | No |
| `This system holds no key to check it with` | No |

The host tests of the market, 418 in `market_proofs`, passed on 2026-12-21; the crate holds 425 now.

## See also

- [Local AI](local-ai.md)
- [Linux programs](linux-programs.md)
- [Privacy networks](privacy-network.md)
- [The desktop](desktop.md#opening-apps)
- [Files](files.md)
- [First boot](../install/first-boot.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
