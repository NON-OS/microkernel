# Marketplace

What the Marketplace and the Terminal command `market` can install on NONOS, how a listing is checked before anything is installed, what needs a network, and how to install a signed `.nonos` package file without the Marketplace.

## What you can install

| Tab | What it lists | In 0.9.3 |
|---|---|---|
| `Models` | The Qwen tiers | 20 tiers. Installing one puts its model files on the [data volume](../overview/glossary-claim-epoch.md#data-volume); the chat program is part of the image. See [Local AI](local-ai.md). |
| `Linux` | Linux apps the signed catalogue lists | The apps of the catalogue from Alpine (editors, git, age, minisign, Monero, KeePassXC, Telegram, zathura and more; `docs/userland/marketplace-catalogue.md`). 25 come from Alpine and six are built from source or pinned: the SimpleX Chat terminal client and its core, and the DarkFi `drk`, `darkirc`, `darkfid` and chat app. The six list only on an image built with a NONOS package mirror. |
| `NONOS` | NONOS apps | None. NONOS apps ship in the image, so the catalogue lists none and the tab says `this catalogue lists no NONOS apps`. A NONOS app from elsewhere comes as a package file; see [Install a package file](marketplace-install-a-package-file.md). |
| `Community` | Apps from other publishers | None yet: `this catalogue lists no community apps yet`. |
| `All` | Everything above | |

Only listings whose id starts with `linux.` can be installed; selecting anything else says `part of this system: start it from the dock` ([`userland/capsule_app_store/src/store/asked_label.rs:33`](../../userland/capsule_app_store/src/store/asked_label.rs#L33 "InImage")), though no image has a dock ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")); type its name in a Terminal instead. The id of a Qwen tier is `linux.qwen-` and the tier word, for example `linux.qwen-small` or `linux.qwen-qwen3-0.6b`.

The head says how many listings the tab and the search match, as `N listed`. A Qwen tier that needs more memory than this machine has is counted there but shown as no card; one line under the list says how many, `N larger tiers need more memory than this machine has` (`userland/capsule_app_store/src/store/tier_fit.rs`).

The catalogue is signed with the marketplace operator key. The flake build behind `make` embeds the signed index and model catalogue committed under `nonos-data/market/` and `nonos-data/models/`, and both are in the tree at this release; the index lists the Qwen tiers. A seal without the operator key leaves those files as they are. Only a build with no such file embeds an empty catalogue, which the market reads as no catalogue at all, and then every tab is empty.

Nothing costs money. A payment [capsule](../overview/glossary-boot-root-record.md#capsule) is in the tree and has build rules, but no kernel profile embeds it, so no 0.9.3 image carries it.

## Programs with a window

Seven of the 31 programs have a box that grants `WAYLAND`: swayimg, Telegram Desktop, KeePassXC, foot, mpv, zathura and the DarkFi chat app. Each opens in its own window inside the NØNOS frame, with a title bar, and gets no other right from that. The rest run in the Terminal. [Linux programs](linux-programs.md#programs-with-a-window) says how a window is drawn and what it can reach.

## Use the Marketplace window

Open `Marketplace` by typing `marketplace` in a Terminal ([`userland/capsule_terminal/src/command/builtin/nox/open_name.rs:31-33`](../../userland/capsule_terminal/src/command/builtin/nox/open_name.rs#L31-L33 "named")); the app list of setup calls it `App store`. The window asks the market for its catalogue, then for the details of each listing one at a time, the selected one first.

| Key | What it does |
|---|---|
| Up, Down, Page Up, Page Down, Home, End | Move through the list. |
| Left and Right | Change tab. |
| `/` | Search, descriptions included. |
| Enter | The next sensible step: install, wait, or open; an app built on this machine starts in the Terminal. |
| `o` | Open an installed listing. |
| `u` | Uninstall. |
| `d` | Install a Qwen tier with its model downloaded directly. |
| `r` | Reload the catalogue. |

The card of the selected listing shows its publisher, version, description and each install gate as a sentence, green when the gate passes and red when it fails.

## Use the Terminal

```
market list
market info linux.qwen-small
market install linux.qwen-small
market uninstall linux.qwen-small
```

Not tested in this release.

`market list` prints as pacman prints a search: a `:: 12 listings` heading, then a row a listing, `linux/htop  htop  [installed]`, the names lined up and the standing in brackets, green when installed, cyan when ready to install, yellow while installing or uninstalling, red when the last try failed and dim when it cannot install here; sent to a file it is the same words with no colour (`row` in `userland/capsule_terminal/src/command/builtin/market/list_row.rs`). `market` asks the same market service as the window, `market.index`, and takes these four forms. `market install` refuses any id that does not start with `linux.`: `NONOS capsules come with the image`. When the market says a listing cannot install, it prints each gate that fails. After `install`, `market info <id>` shows how the install goes.

## How a listing is checked before it installs

```mermaid
flowchart LR
    window["Marketplace window"] --> market["market.index"]
    window --> kernel["kernel install queue"]
    kernel --> market
    kernel --> installer["app.linux.install"]
    installer --> anon["net.anon"]
    installer --> fetch["tool.model-fetch"]
    fetch --> volume["data volume"]
```

The catalogue is signed. The market service, `market.index`, loads the catalogue built into the image, then a newer one at `/nonos/marketplace/index.bin` if there is one. It accepts a catalogue only from an operator key in its trusted list, which holds one key in this release. The market holds no Network [capability](../overview/glossary-boot-root-record.md#capability), so it never fetches a catalogue itself.

Each release must then pass eleven gates. The first six hold for every release, the four after them for what a listing sells, and the last for the bond of the seller. The window gives each gate one row, in the words of the last two columns:

| Gate | Passes when | Passing, the window says | Failing, the window says |
|---|---|---|---|
| `index signature` | The signature of the operator over the catalogue verifies, or, for a community listing, the chain lists the release (below). | The marketplace operator signed the catalogue | The catalogue signature did not verify |
| `package present` | The release names a package URL, a package hash and a manifest hash. | It names a package and its hashes | It names no package to fetch |
| `publisher signature` | The release publisher signature verifies. | The publisher signed this release | The publisher signature did not verify |
| `operator validation` | The operator marked the release validated, or, for a community listing, bonded machines reproduced it (below). | The operator validated this release | The operator has not validated this release |
| `architecture` | The release runs on `x86_64-nonos` or `x86_64-linux`, and needs kernel ABI 1 at most. | It runs on this kind of machine | It is built for another kind of machine |
| `attestation` | The release carries a proof trailer hash, or it is a `linux.` listing for `x86_64-linux`, whose proof this machine makes after it has checked the bytes. | It carries a proof the system accepts | It carries no proof the system accepts |
| `commerce` | The listing is free, or the publisher signed the release and publisher and payee both confirm its price and payee. | It is free, or publisher and payee signed it | Publisher and payee have not both signed it |
| `release attest` | The listing is free, or the payee attested to these release bytes. | It is free, or the payee attested to it | The payee has not attested to this release |
| `guest policy` | The listing is not a `linux.` one, or its release carries a guest policy naming it, or it is a Qwen tier the image boxes itself. | It needs no guest policy, or has a valid one | Its guest policy is missing or not valid |
| `price` | The price shown agrees with what the listing sells. | Its shown price matches what it sells | Its shown price contradicts what it sells |
| `bond` | The listing sells nothing that needs a bond, or the seller holds an active one for it. | It sells nothing that needs a seller bond; The seller holds an active bond | The bond of the seller has not been read yet, until the market reads it; then why it fails |

A bond that fails says why: it is for another payee or publisher key, not active, too small, too small for its escrow price, not bought yet, or its listing on chain differs from the one shown. When the pane is too short for every row, the failing gates come first and a last line counts the rest.

A listing published on this machine, of a developer key the person trusted, names `this machine` as its validator, so its two operator gates read in its own words: `index signature` says `Published and signed on this machine` and `operator validation` says `You trusted this developer key on this machine`. Its proof gate passes only when the release names the start tag of its build as proof anchor 1, and then says `Proved by this machine at build, not portable`: the kernel checks that tag at every start, and the listing never installs on another machine. Every other row, and every failing row, reads as above.

A community listing nobody vouched for on this machine passes those two gates from the chain alone, with no operator. Starting it still asks the person to trust its developer key: the chain shows the evidence, and the person decides. `index signature` passes when settle proves, from a storage proof against a verified head, that the NoxListingRegistry row of the release holds its release hash, was published and is not withdrawn: only a bonded machine can write that row, and the listing id it is filed under is derived from the publisher key. `operator validation` passes when, on top of that, settle proves the same way that NoxReleaseRegistry counts the package as reproduced by bonded machines from the source the release anchors, recomputing `reproduced` from the claim and the time of the verified block. The two rows then say `Its registry row on chain is proven to hold it` and `Bonded machines reproduced it from its source`, and, failing, `No proven registry row on chain holds it yet` and `Bonded machines have not reproduced it yet`. The registry is deployed on no public chain in this release, so a community listing passes these gates only on the local test chain.

The card of such a listing has a `Developer key` row: the BLAKE3-256 id of the key that signed it, 64 lowercase hex digits in groups of four, the same id the trust prompt names, so the two can be compared digit for digit.

When the release of such a listing is vouched for, the card also shows `Built on this machine`: a `Recipe` row with the recipe digest of the build and a `Start tag` row with BLAKE3-256 of its start tag, both in groups of four, then the sentence `The kernel checks this start tag every time the app starts.` The market sends these proof anchors at the end of its release reply, after the escrow fields.

To trust the key of an app built on this machine (`nonos dev build`, then `nonos dev publish`, listed as `community.NAME`), the Marketplace asks the desktop shell, and the shell, not the Marketplace, shows the prompt `Trust this developer key?` over every window: the app name, `Apps signed by this key run on this machine with the rights they ask for.`, and `Developer key` with the same id as the card. Only a click on `Trust` approves it; no key does, and Esc, `Not now` or a click outside leave the key untrusted (`Not trusted`). On `Trust` the shell hands the key to the market service, the only sender it takes a key from, and says `Trusted the developer key of NAME`, or `The market did not take the key` with the reason.

To stop trusting a key, because it was lost or to move to a new one, select a listing of it and press `t`. The shell shows `Stop trusting this developer key?` with the same id, and only a click on `Stop trusting` takes it back (`Keep` or Esc leave it trusted, `Still trusted`). Every listing of the key is then listed and not installed until the key is trusted again, and the shell says `Stopped trusting the developer key of NAME`.

Such an app is not fetched or installed: it was built in `/home/nonos/NAME` and runs only through the Terminal. When its release is vouched for and every gate passes, Enter asks the Terminal (`app.terminal`) to start it in a tab, and the window says `asking the Terminal to start it` until the Terminal answers: `started in a Terminal tab`, `not built on this machine: build it with nonos dev build`, `every Terminal tab is busy: close one, then ask again`, or `the Terminal refused the name`. With no Terminal open it says `the Terminal is not running: open it, then press Enter`. A listing of a key not trusted, or with a gate failing, does not start.

From build to run: build the app with `nonos dev build`, publish it with `nonos dev publish`, and it is listed as `community.NAME`. Press Enter on it: while its key is not trusted, the Marketplace asks the shell for the trust prompt and says `the system asks you to trust its developer key` (or `another prompt is open: answer it, then press Enter`, or `the system did not ask:` with the reason). Click `Trust` in the prompt. The Marketplace reads the release again every few seconds for two minutes, or at once on `r`; once it reads as vouched for, press Enter and the app runs in a Terminal tab.

Passing the gates in the window decides nothing on its own. The Marketplace window only queues a request with the kernel install queue. The kernel asks `market.index` for its verdict again, refuses the install when setup turned `Linux and Qwen` off, and hands the release package hash to the installer, `app.linux.install`. Then:

- A Qwen tier: the chat program must be the one in the store, by the BLAKE3 the catalogue pins, and each model file must have its pinned SHA-256. The model fetcher, `tool.model-fetch`, streams the files to the kernel, which links a file on the data volume only when its SHA-256 is the pin.
- A Linux package: the package chosen is held to the BLAKE3 the catalogue pins, and what it depends on to the signed index of the distribution itself.

The proof of a Linux package is made on this machine after its bytes check out. Such a program runs only if the `Installed software` step of setup was answered `Also software installed here`; the other answer is `Only NONOS software`. A Qwen tier installs only model files, and its chat program is part of the image.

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
| `Tor did not build a circuit within 3 minutes; retry, or press d to download direct (the mirror sees this machine address)` | Yes |
| `This system has no mirror for it` | No |
| `This system holds no key to check it with` | No |

The host tests of the market pass on this commit.

Continued in [Marketplace: Install a package file](marketplace-install-a-package-file.md).

## See also

- [Local AI](local-ai.md)
- [Linux programs](linux-programs.md)
- [Privacy networks](privacy-network.md)
- [The desktop](desktop.md#opening-apps)
- [Files](files.md)
- [First boot](../install/first-boot.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
