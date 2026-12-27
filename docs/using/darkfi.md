# DarkFi

2026-10-29. DarkFi is a peer-to-peer network with its own chain, wallet and chat, which its authors design for anonymity. NØNOS lists four DarkFi programs in the Marketplace, all built here from DarkFi v0.5.0 (commit `2e2de47c…`) without tor or i2p. Each runs in its own Linux box. Each claim is marked *booted*, *host-tested* (the listing and its content) or *design*.

## What is listed

| Listing | What it is |
|---|---|
| `linux.nonos-darkfi-darkirc` | **DarkIRC (P2P chat)**, in the Terminal: the DarkFi `darkirc` daemon with suckless `sic`, a small IRC client, in the same box. |
| `linux.nonos-darkfi-drk` | **DarkFi wallet (drk)**, in the Terminal: a prompt that runs the DarkFi `drk` once per line, with a darkfid node you name. |
| `linux.nonos-darkfi-darkfid` | **DarkFi local dev chain**, in the Terminal: darkfid on its localnet, the minerd that mines it, and the drk prompt, in one box with no network. |
| `linux.nonos-darkfi-app` | **DarkFi (chat app)**, the DarkFi desktop app (`bin/app`), with DarkIRC built in. It opens in its own window. It is software-rendered: the Mesa softpipe, bundled in its content, draws on the CPU with no GPU, so it is slower than on other systems. Copy and paste works inside the app, not with other apps. |

**Not on NØNOS: a testnet or mainnet node.** A home holds 16 MiB, and a chain that syncs from its peers does not fit. The wallet asks a node elsewhere; the local dev chain is a chain of its own.

## The DarkFi wallet

Opening it runs `nonos-drk` (tools/nix/sources/drk-prompt.c):

1. **A passphrase.** The first run asks for the passphrase of the wallet, twice, 8 characters or more. It writes the config of drk itself at the commit into the home, `/root/.config/darkfi/drk_config.toml` (mode 0600), with that passphrase in place of the drk default `changeme`, which drk refuses. The drk option `fun`, a sound for each payment, is off, as a box has no audio.
2. **The wallet.** It makes the wallet (`wallet --initialize`), its first key (`wallet --keygen`), and makes that the default address.
3. **The prompt.** `drk testnet>` runs drk once per line: `wallet --address`, `wallet --balance`, `scan`, `transfer …`. One `|` joins two commands, as in `transfer 1 DRK <address> | broadcast`.
4. **The node.** `:node tcp://host:port` (or `tcp+tls://`) names the darkfid it asks, a node you run elsewhere, reached over Tor. It never learns your address, but it sees which coins your wallet asks about. Until one is set, a command that needs a node says the connection was refused.

| Type | To |
|---|---|
| `:node tcp://host:port` | name the darkfid to ask |
| `:help` | the help of drk itself, and these |
| `:quit` | leave |

*host-tested*: in a chroot, the passphrase is asked twice, the wallet and its key are made, `wallet --balance` answers, and `:node` sets the testnet endpoint. The home is 144 KB. *design*: on a device.

## The DarkFi local dev chain

Opening it runs `nonos-darkfi-localnet` (tools/nix/sources/darkfi-localnet.c):

1. **The wallet first.** It is made as above, on localnet, so the darkfid config in the home names its address as the recipient of what is mined. Its drk, prompt and drk config are its own, under `/usr/lib/nonos-darkfi-localnet`, so it installs beside the wallet listing, which owns `/usr/bin/drk`.
2. **The chain.** It starts minerd with its config at the commit, then `darkfid -n localnet`. Both listen on the loopback of the box itself only: the darkfid RPC on 8240, minerd on 28467.
3. **The prompt.** Once the darkfid RPC answers, it runs `drk localnet>`. `scan` reads the mined blocks into the wallet, and `wallet --balance` shows the DRK mined so far.
4. **The end.** `:quit` stops darkfid and minerd.

**Its box.** A terminal (TTY), its home (FILES_HOME), listeners on its own loopback (NET_LISTEN_LO), and JIT, as wasmer compiles each contract and RandomX the proof of work. It has no network at all: the chain, and its coins, belong to this box alone.

**How long a home lasts.** The chain starts at about 5.7 MB and grows about 20 KB a block. A 16 MiB home holds some hundreds of blocks, a few hours. Live, the default, it is gone at power off.

*host-tested*: in a chroot, 6 blocks were mined in 5 minutes on a slow CPU, `scan` found each reward, `wallet --balance` showed 120 DRK, `:quit` stopped both daemons, and the home was 5.8 MB; it also runs with the files of the wallet listing beside it. *booted* on KVM for the other three DarkFi listings and SimpleX; this one was refused there before it carried its own drk (another installed package held `/usr/bin/drk`). *design*: on a device.

## DarkIRC in the Terminal

Opening it runs `nonos-darkirc` (tools/nix/sources/darkirc-launch.c):

1. **A nick.** The first run asks for one, letters and digits, and keeps it in the home, `/root/.config/nonos-darkirc/nick`.
2. **darkirc.** It starts with the config its content carries, `/usr/share/nonos-darkirc/darkirc_config.toml`, which is the DarkFi default at the commit. So it does not stop to write one, as darkirc alone does on a first run. It listens on the loopback of the box only: IRC on 6667, its RPC on 26660. No other box reaches either.
3. **sic.** Once the darkirc IRC port answers, sic connects to it, and darkirc joins you to its default channels (`#dev`, `#random` and the rest). The history fills in as the channels sync from peers.

| Type | To |
|---|---|
| `:j #dev` | join a channel |
| `:s #dev` | send plain lines there |
| `:m #dev text` | say something in a channel |
| `:l #dev` | leave a channel |
| Ctrl-D | quit. darkirc stops with sic. |

**Its home stays small.** darkirc as DarkFi ships it builds two RLN proving keys on its first start and keeps them, about 275 MB, far past an app 16 MiB home. They would only sign messages for an RLN identity, which is not set by default, and darkirc sends without one, so the NØNOS build makes neither (darkfi.patch). The home holds about 1.2 MB after a first run.

*host-tested*: the launcher, darkirc and sic run together in a chroot, sic gets the welcome and the channels' topics, a line sent to `#dev` comes back, darkirc stops with sic, and the home is 1.2 MB. *design*: on a device.

**How it reaches its peers.** The config its content carries is the DarkFi config at the commit. It allows one transport, `tcp+tls`, and names two seeds, `lilith0.dark.fi:25551` and `lilith1.dark.fi:25551`. darkirc dials them as plain connects, which the box carries over Tor by name. The peers a seed then gives it are dialled the same way, on the ports they advertise; the darkirc default is 26661. So DarkIRC joins its peers only through a Tor exit whose policy lets 25551 out, and then the peers' ports.

- When no exit in the consensus lets the port out, the connect now fails at once with ENETUNREACH, and the Terminal says `[LINUX] net: Tor could not open a stream: no exit in the consensus lets this port out`. It no longer waits 45 s. darkirc tries its other seed, sic still starts, and the channels stay empty.
- The same config names two other seeds, on port 25552, as Tor onion services (`tor://...onion`). They are left out: darkirc dials a `tor://` seed only through its own tor transport, which this build does not have.
- darkirc v0.5.0 has a `socks5` transport that could dial through the SOCKS endpoint of the box at 127.0.0.1:9050. It is built only with i2p, which this build leaves out.

What remains outside NØNOS: a Tor exit that accepts 25551 and 26661, or a DarkFi seed on a port exits carry, such as 443. *design*: neither is in place, and no device has been seen to join the DarkIRC peers.

## Install them

They come from the NØNOS package mirror. On the 0.9.3 release image that is `http://mirror.nonos.software/linux/<blake3>.tar`, fetched over the Anyone network that release joined; images built since fetch it over Tor. On a development boot it is `tools/nonos-mirror-relay --content <dir>` ([the development mirror](../build/dev-mirror.md)). Plain HTTP is enough: the signature of each listing pins the BLAKE3 of the content, which the device checks before unpacking ([the catalogue](../userland/marketplace-catalogue-from-source.md#apps-built-from-source)). From the Terminal:

```
market install linux.nonos-darkfi-app
market install linux.nonos-darkfi-darkirc
market install linux.nonos-darkfi-drk
market install linux.nonos-darkfi-darkfid
```

or choose them in the Linux tab of the Marketplace. *host-tested* (the listing and the bytes of the mirror); *design* (the install)

**The boxes.** The chat app gets a window (WAYLAND), its own home (FILES_HOME) and outbound streams over the anonymity network only (NET_ANON), and listens on nothing. DarkIRC gets a terminal (TTY), its home, NET_ANON, and a listener on its own loopback (NET_LISTEN_LO), for sic. Neither sees your other files. *host-tested* (the policies)

**How the app draws.** EGL finds the Mesa driver of the app itself at `/usr/lib/nonos-darkfi-app/mesa/lib/dri`, built into the driver path. The Linux box names a driver path only where the store has `/usr/lib/nonos-mesa`, so it never points the app away from its own. *host-tested*

## A live session or a kept home

- **Live, the default.** A home lasts until the machine powers off. Then the chat history and the keys are gone, for good.
- **Kept.** On a machine installed to disk, with keeping chosen at setup, a home is kept across reboots, sealed under this machine key (kept homes). *design*: kept homes are not in yet.
- **The size limit.** On 2026-12-20 a kept home holds 16 MiB and 128 names ([`home.rs:32-34`](../../userland/capsule_linux/src/linux/file/system/declared/home.rs#L32-L34 "HOME_NAMES")); only the Monero and Telegram homes are allowed 64 MiB ([`home_listings.rs:63-64`](../../userland/capsule_linux/src/linux/app/home_listings.rs#L63-L64 "LARGER")). A long chat history can pass that.

## How it reaches the network

The chat app and DarkIRC dial the DarkFi seeds, `tcp+tls://lilith0.dark.fi:25551` and `lilith1`, then the peers they name. Every peer is dialled over Tor, or Nym when that is the chosen network, never direct, and a failure never falls back to the clear net. The name of a seed is resolved at the exit, never in the clear. *design*

The wallet dials only the node you name, and the local dev chain dials nothing. Port 25551 is not in the policy of every exit. net.anon draws a circuit to an exit that takes the port of the stream, and sends a refused open once more to another exit. The tor and i2p transports are built out. *host-tested* (the net.anon exit-port proofs)

## Where this comes from

- The recipes: `userland/capsule_market/linux-catalogue.json`. Their pins: `linux-catalogue.sources.lock.json`.
- The builds: `tools/nix/sources/darkfi-app-*.sh`; for DarkIRC `darkfi-build.sh` then `darkirc-box.sh`; for the wallet and the local chain `darkfi-build.sh` (drk, darkfid, minerd) then `darkfi-wallet-box.sh`.
- All four at once: `tools/nonos-darkfi-contents` on the machine that builds them runs those builds in order, resumes where a run stopped, holds each content to its pin and keeps the ones that hold in `NONOS_LINUX_SOURCES_CACHE`, where the seal finds them. `--check` names what the machine lacks (Rust 1.97.0 with its musl and wasm std, root for the app's chroot, the disk) and builds nothing. [`nonos_linux_sources/darkfi.py:66`](../../tools/nonos_linux_sources/darkfi.py#L66 "lacking")

**Building the four on the computer that seals.** The builds need root, for the chroot of the app, and the seal reads the cache of the user who runs it, so the paths are given whole rather than left to the home of root:

```
nix develop
rustup toolchain install 1.97.0
rustup target add --toolchain 1.97.0 x86_64-unknown-linux-musl wasm32-unknown-unknown
sudo env "PATH=$PATH" "RUSTUP_HOME=$HOME/.rustup" "CARGO_HOME=$HOME/.cargo" \
  python3 tools/nonos-darkfi-contents --work "$HOME/nonos-darkfi" \
  --cache "$HOME/.cache/nonos/linux-sources" --check
sudo env "PATH=$PATH" "RUSTUP_HOME=$HOME/.rustup" "CARGO_HOME=$HOME/.cargo" \
  python3 tools/nonos-darkfi-contents --work "$HOME/nonos-darkfi" \
  --cache "$HOME/.cache/nonos/linux-sources"
sudo chown -R "$USER" "$HOME/nonos-darkfi" "$HOME/.cache/nonos/linux-sources"
```

The run refuses to start with less than 30 GiB free under the work directory. [`nonos_linux_sources/darkfi.py:61`](../../tools/nonos_linux_sources/darkfi.py#L61 "DISK_GB") drk alone, on a computer with 4 cores, took 685 s and held a 1.4 GiB target, 625 MiB of the cargo registry and a 167 MiB clone; the other steps have not been timed, and each prints its wall time and what the work directory holds. Each content is bundled as the seal bundles it, and its BLAKE3 and size are held to `B` and `S` in the sources lock; one that holds goes into the cache as `<B>.tar`, and one that does not is named with what it gives and what is pinned, and the run fails without writing a pin. [`nonos_linux_sources/darkfi.py:102`](../../tools/nonos_linux_sources/darkfi.py#L102 "held") The seal then takes each from that cache with no hand step, held to the same pin. [`nonos_linux_sources/cache.py:29`](../../tools/nonos_linux_sources/cache.py#L29 "where") Built on another computer, the four reach the seal only through the content branch, `content/linux-sources`, which is a push by the owner, or by copying the four `<B>.tar` files into that cache by hand.
