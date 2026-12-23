# Privacy: What leaves only when you ask

Part of [Privacy](privacy.md).

Nothing on this page is dialled until you open the program and ask it to
connect. Which network carries it is your [network
choice](../using/privacy-network.md), except where a row says otherwise.

## Programs on the desktop

| Address | Who | When | How to turn it off |
|---|---|---|---|
| `html.duckduckgo.com` ([code](../../userland/capsule_browser/src/browser/shell/search.rs#L22 "html.duckduckgo.com")) | Browser | You search from the address bar | Type an address instead |
| `fonts.googleapis.com` ([code](../../userland/capsule_browser/src/browser/fetch/webfont_shim.rs#L49 "fonts.googleapis.com")) | Browser | A page you open asks for a Google web font | Do not open such pages |
| `neverssl.com`, `httpforever.com`, `info.cern.ch`, `example.com` ([1](../../userland/capsule_browser/src/browser/paint/start/shortcut_data.rs#L24 "neverssl.com"), [2](../../userland/capsule_browser/src/browser/paint/start/shortcut_data.rs#L27 "httpforever.com"), [3](../../userland/capsule_browser/src/browser/paint/start/shortcut_data.rs#L26 "info.cern.ch"), [`userland/capsule_terminal/src/command/builtin/nox/help.rs:55`](../../userland/capsule_terminal/src/command/builtin/nox/help.rs#L55 "example.com")) | Browser | You click that home page shortcut | Do not click it |
| `ethereum-rpc.publicnode.com`, `mainnet.gateway.tenderly.co`, `rpc.mevblocker.io` ([1](../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs#L55 "ethereum-rpc.publicnode.com"), [2](../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs#L55 "mainnet.gateway.tenderly.co"), [3](../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs#L55 "rpc.mevblocker.io")) | Wallet | You open the wallet on mainnet; never Direct | Do not open the wallet |
| `ethereum-sepolia-rpc.publicnode.com`, `sepolia.gateway.tenderly.co` ([1](../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs#L73 "ethereum-sepolia-rpc.publicnode.com"), [2](../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs#L74 "sepolia.gateway.tenderly.co")) | Wallet | The same on Sepolia | The same |
| `rpc.sepolia.ethpandaops.io` ([code](../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs#L75 "rpc.sepolia.ethpandaops.io")) | Wallet | The same on Sepolia | The same |
| `1.rpc.thirdweb.com`, `eth.rpc.blxrbdn.com`, `eth-mainnet.public.blastapi.io` ([1](../../userland/shield_core/src/evm/network_chains.rs#L14 "1.rpc.thirdweb.com"), [2](../../userland/shield_core/src/evm/network_chains.rs#L15 "eth.rpc.blxrbdn.com"), [3](../../userland/shield_core/src/evm/network_chains.rs#L16 "eth-mainnet.public.blastapi.io")) | Shield | You use the NOX Shield on mainnet; Nym or Tor only | Do not use the Shield |
| `rpc.flashbots.net`, `sepolia.rpc.thirdweb.com` ([1](../../userland/shield_core/src/evm/network_chains.rs#L18 "rpc.flashbots.net"), [2](../../userland/shield_core/src/evm/network_chains.rs#L33 "sepolia.rpc.thirdweb.com")) | Shield | The same | The same |
| `ethereum-beacon-api.publicnode.com`, `lodestar-mainnet.chainsafe.io` ([1](../../userland/capsule_nox_settle/src/net/beacon.rs#L27 "ethereum-beacon-api.publicnode.com"), [2](../../userland/capsule_nox_settle/src/net/beacon.rs#L27 "lodestar-mainnet.chainsafe.io")) | Settlement worker | It proves a mainnet read from a sync committee head; Nym or Tor, never Direct | No desktop build has it |
| `huggingface.co` ([code](../../tools/nonos_qwen_tier/download.py#L28 "huggingface.co")) | Model fetch | You download a Qwen model; Tor unless you ask for Direct | Do not download |
| `dl-cdn.alpinelinux.org` ([code](../../userland/capsule_linux/src/linux/install/mirror.rs#L28 "dl-cdn.alpinelinux.org")) | Linux installer | You install a Linux package; Tor, or direct to a private address | Do not install |
| Where the program policy or box lets it reach | Linux program | You run a Linux program whose signed market policy grants NET_ANON, or, in the Terminal, a box naming `net:` destinations. The personality holds no network: at the first stream of the run, net.anon or net.socks5 grants that one run the anonymity network on what the kernel reports, the policy vouched for and its program proved in that run, or the box as typed. Its traffic goes over Nym or Tor only, and a box only to the destinations it names | Do not run that program, or uninstall it |

The browser and the terminal go wherever you point them; this list covers only
the places their code names. The model catalogue carries the Qwen file URLs as
signed data, written at build time by
[`tools/nonos_qwen_tier/download.py`](../../tools/nonos_qwen_tier/download.py#L28 "huggingface").

| Address | Who | When | How to turn it off |
|---|---|---|---|
| `etherscan.io`, `sepolia.etherscan.io` ([1](../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs#L65 "etherscan.io"), [2](../../userland/capsule_wallet_nonos/src/wallet/chain_nets.rs#L83 "sepolia.etherscan.io")) | Wallet | Never dialled: shown as text | Nothing to turn off |

## Hidden services

| Address | Who | When | How to turn it off |
|---|---|---|---|
| `mforujillfk4w5h2zqgxdzendn3qb2zes4r2h57ownojshhmtcdzgdyd.onion` ([code](../../userland/shield_core/src/net/pools.rs#L17 "mforujillfk4w5h2zqgxdzendn3qb2zes4r2h57ownojshhmtcdzgdyd.onion")) | Shield | Pool landers, as Tor onion services, the first tried first | Do not use the Shield |
| `lfpw5uoslfiqmwsc7o2d2qts3grmfnixrhae3hkgkv6x4dlxpvafp4yd.onion` ([code](../../userland/shield_core/src/net/pools.rs#L18 "lfpw5uoslfiqmwsc7o2d2qts3grmfnixrhae3hkgkv6x4dlxpvafp4yd.onion")) | Shield | The same | The same |
| `7ywwruseitmycfjwh2upbecetm6edej7pkxpp4xtzmtioes4ubs63kad.onion` ([code](../../userland/shield_core/src/net/pools.rs#L19 "7ywwruseitmycfjwh2upbecetm6edej7pkxpp4xtzmtioes4ubs63kad.onion")) | Shield | The same | The same |
| `g7uyxmffgim7sneprrkdp4ecshupvd3kuaadho6f7e2gcd3gazimriyd.onion` ([code](../../userland/shield_core/src/net/pools.rs#L20 "g7uyxmffgim7sneprrkdp4ecshupvd3kuaadho6f7e2gcd3gazimriyd.onion")) | Shield | The same | The same |
| `ewjq3ue43pclh6qyx3triup7org64nykbjgy7tmderlzzx27kstfdiqd.onion` ([code](../../userland/shield_core/src/net/pools.rs#L21 "ewjq3ue43pclh6qyx3triup7org64nykbjgy7tmderlzzx27kstfdiqd.onion")) | Shield | The same | The same |

Hidden services never leave their network: this machine reaches them through a
circuit and never learns or dials their address.

## Only in builds a person chooses

| Address | Who | When | How to turn it off |
|---|---|---|---|
| `162.159.200.1` ([code](../../userland/capsule_net_ntp/src/sync.rs#L17 "162.159.200.1")) | `net_ntp` | Clock sync on UDP 123, in the `microkernel-net-ntp` build only | Do not build it |
| `1.1.1.1` ([code](../../userland/capsule_net_dns/src/state.rs#L18 "1.1.1.1")) | `net_dns` | the default resolver of the older stack; the desktop uses the DHCP lease | Not built with `net_core` |
| `10.0.2.2` ([code](../../userland/capsule_linux/src/linux/install/mirror.rs#L30 "10.0.2.2")) | Linux installer; records probe | Alpine packages from the relay of the host, in a development image only on port 8080 (`dev-mirror`, [the development mirror](../build/dev-mirror.md)); the throughput sink of `tools/nonos-records` on port 5201, in the `records` profile only | No release image has it |
| `10.0.2.100` ([code](../../userland/nonos_route_link/src/devnet.rs#L28 "10.0.2.100")) | Route link | The RPC of the local test chain on the QEMU user network, which `nonos-qemu --dev-chain` forwards to the node on the host, in a `devnet` build only | No release image has it |

| Build setting | Who | What it names | When it is dialled |
|---|---|---|---|
| `NONOS_PACKAGE_MIRROR` ([code](../../userland/capsule_linux/src/linux/install/image/route_use.rs#L19 "NONOS_PACKAGE_MIRROR")) | Linux installer | The NONOS mirror for the in-tree tools | You install one |
| `NONOS_DEB_MIRROR`, `NONOS_DEB_HOST` ([1](../../userland/capsule_linux/src/linux/install/deb/source.rs#L20 "NONOS_DEB_MIRROR"), [2](../../userland/capsule_linux/src/linux/install/deb/source.rs#L20 "NONOS_DEB_HOST")) | Linux installer | Kali archive, from `nonos.toml` `linux_debian`; empty, none | You install a Debian package |
| `NONOS_PACMAN_MIRROR`, `NONOS_PACMAN_HOST` ([1](../../userland/capsule_linux/src/linux/install/pacman/source.rs#L20 "NONOS_PACMAN_MIRROR"), [2](../../userland/capsule_linux/src/linux/install/pacman/source.rs#L20 "NONOS_PACMAN_HOST")) | Linux installer | A pacman mirror; unset, none | You install one |
| `NONOS_FAST_MIRROR` ([code](../../userland/capsule_linux/src/linux/install/image/route_use.rs#L28 "NONOS_FAST_MIRROR")) | Linux installer | The address an app image chunks are fetched from directly, off the mixnet, with the `install-fast-route` feature); no build turns the feature on until the project signs it off | Never today; with the feature built, only while `/etc/nonos-install-fast-route` says `on` |

`capsule_nox_settle` names the mainnet and Sepolia RPC hosts above
([`hosts.rs`](../../userland/capsule_nox_settle/src/net/hosts.rs#L30 "publicnode")) and calls
them on its own, at start and every six hours
([`DRAIN_EVERY_MS`](../../userland/capsule_nox_settle/src/drain/timer.rs#L26 "DRAIN_EVERY_MS")), and asks the two beacon hosts
for the head of the chain when a read must be proven; it is in no desktop
build.
