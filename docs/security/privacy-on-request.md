# Privacy: What leaves only when you ask

Part of [Privacy](privacy.md).

Nothing on this page is dialled until you open the program and ask it to
connect. Which network carries it is your [network
choice](../using/privacy-network.md), except where a row says otherwise.

## Programs on the desktop

| Address | Who | When | How to turn it off |
|---|---|---|---|
| `html.duckduckgo.com` | Browser | You search from the address bar | Type an address instead |
| `fonts.googleapis.com` | Browser | A page you open asks for a Google web font | Do not open such pages |
| `neverssl.com`, `httpforever.com`, `info.cern.ch`, `example.com` | Browser | You click that home page shortcut | Do not click it |
| `ethereum-rpc.publicnode.com`, `mainnet.gateway.tenderly.co`, `rpc.mevblocker.io` | Wallet | You open the wallet on mainnet; never Direct | Do not open the wallet |
| `ethereum-sepolia-rpc.publicnode.com`, `sepolia.gateway.tenderly.co` | Wallet | The same on Sepolia | The same |
| `rpc.sepolia.ethpandaops.io` | Wallet | The same on Sepolia | The same |
| `1.rpc.thirdweb.com`, `eth.rpc.blxrbdn.com`, `eth-mainnet.public.blastapi.io` | Shield | You use the NOX Shield on mainnet; Nym or Tor only | Do not use the Shield |
| `rpc.flashbots.net`, `sepolia.rpc.thirdweb.com` | Shield | The same | The same |
| `ethereum-beacon-api.publicnode.com`, `lodestar-mainnet.chainsafe.io` | Settlement worker | It proves a mainnet read from a sync committee head; Nym or Tor, never Direct | No desktop build has it |
| `huggingface.co` | Model fetch | You download a Qwen model; Tor unless you ask for Direct | Do not download |
| `dl-cdn.alpinelinux.org` | Linux installer | You install a Linux package; Tor, or direct to a private address | Do not install |
| Where the program policy or box lets it reach | Linux program | You run a Linux program whose signed market policy grants NET_ANON, or, in the Terminal, a box naming `net:` destinations. The personality holds no network: at the first stream of the run, net.anon or net.socks5 grants that one run the anonymity network on what the kernel reports, the policy vouched for and its program proved in that run, or the box as typed. Its traffic goes over Nym or Tor only, and a box only to the destinations it names | Do not run that program, or uninstall it |

The browser and the terminal go wherever you point them; this list covers only
the places their code names. The model catalogue carries the Qwen file URLs as
signed data, written at build time by `tools/nonos_qwen_tier/download.py`.

| Address | Who | When | How to turn it off |
|---|---|---|---|
| `etherscan.io`, `sepolia.etherscan.io` | Wallet | Never dialled: shown as text | Nothing to turn off |

## Hidden services

| Address | Who | When | How to turn it off |
|---|---|---|---|
| `mforujillfk4w5h2zqgxdzendn3qb2zes4r2h57ownojshhmtcdzgdyd.onion` | Shield | Pool landers, as Tor onion services, the first tried first | Do not use the Shield |
| `lfpw5uoslfiqmwsc7o2d2qts3grmfnixrhae3hkgkv6x4dlxpvafp4yd.onion` | Shield | The same | The same |
| `7ywwruseitmycfjwh2upbecetm6edej7pkxpp4xtzmtioes4ubs63kad.onion` | Shield | The same | The same |
| `g7uyxmffgim7sneprrkdp4ecshupvd3kuaadho6f7e2gcd3gazimriyd.onion` | Shield | The same | The same |
| `ewjq3ue43pclh6qyx3triup7org64nykbjgy7tmderlzzx27kstfdiqd.onion` | Shield | The same | The same |

Hidden services never leave their network: this machine reaches them through a
circuit and never learns or dials their address.

## Only in builds a person chooses

| Address | Who | When | How to turn it off |
|---|---|---|---|
| `162.159.200.1` | `net_ntp` | Clock sync on UDP 123, in the `microkernel-net-ntp` build only | Do not build it |
| `1.1.1.1` | `net_dns` | the default resolver of the older stack; the desktop uses the DHCP lease | Not built with `net_core` |
| `10.0.2.2` | Linux installer; records probe | Alpine packages from the relay of the host, in a development image only on port 8080 (`dev-mirror`, [the development mirror](../build/dev-mirror.md)); the throughput sink of `tools/nonos-records` on port 5201, in the `records` profile only | No release image has it |
| `10.0.2.100` | Route link | The RPC of the local test chain on the QEMU user network, which `nonos-qemu --dev-chain` forwards to the node on the host, in a `devnet` build only | No release image has it |

| Build setting | Who | What it names | When it is dialled |
|---|---|---|---|
| `NONOS_PACKAGE_MIRROR` | Linux installer | The NONOS mirror for the in-tree tools | You install one |
| `NONOS_DEB_MIRROR`, `NONOS_DEB_HOST` | Linux installer | Kali archive, from `nonos.toml` `linux_debian`; empty, none | You install a Debian package |
| `NONOS_PACMAN_MIRROR`, `NONOS_PACMAN_HOST` | Linux installer | A pacman mirror; unset, none | You install one |
| `NONOS_FAST_MIRROR` | Linux installer | The address an app image chunks are fetched from directly, off the mixnet, with the `install-fast-route` feature); no build turns the feature on until the project signs it off | Never today; with the feature built, only while `/etc/nonos-install-fast-route` says `on` |

`capsule_nox_settle` names the mainnet and Sepolia RPC hosts above and calls
them on its own, at start and every six hours, and asks the two beacon hosts
for the head of the chain when a read must be proven; it is in no desktop
build.
