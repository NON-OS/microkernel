# Privacy networks: Nym, Tor and Direct

Choose the connections of which network NONOS leave through, and know what each choice hides and what it does not.

## The three choices

| Choice | How a connection leaves | Who sees the address of this machine | Cost |
|---|---|---|---|
| `Nym mixnet` (the default) | `net.socks5`, then `net.nym`: packets mixed and delayed through a gateway and three mix layers to an exit | The Nym entry gateway, and your local network, which sees that you use Nym | Slow: every packet is delayed on purpose. |
| `Tor` | `net.anon`: an onion circuit through three Tor relays, guard, middle and exit | The guard relay, and your local network, which sees that you use Tor | Much faster than the mixnet. |
| `Direct` | `net.sockets` straight to the host | Every site, every mirror and your local network | Fastest, and nothing hides you. |

The labels are the ones Settings shows. The Nym mixnet is the default: setup `Network route` step lists `Nym mixnet (default)` first, and a value the [policy store](../overview/glossary-peer-list.md#policy-store) does not hold, does not know or cannot answer is read as Nym, never as Direct.

The words of Setup for each choice: the mixnet "Hides who you talk to, even from someone watching the whole internet"; Tor means "Sites never see this machine address" and "Someone watching both ends at once could match the traffic"; Direct means "Every site, the model mirror and your own network see this machine address".

## Switch networks

1. Open Settings and pick `Network`.
2. Change the `Default network` row to `Nym mixnet`, `Tor` or `Direct`.

The choice holds from the next connection: every program that asks `nonos_route_link` reads it again for each connection it opens. The browser reads it once, when it opens. After that its own network panel decides, from its next request until it closes, so a browser already open keeps its network when you change this row.

A choice never falls back. If the chosen network is not running, the connection fails and says so, for example `the Nym mixnet, the default, is not running`. Nothing is retried over another network, and never over Direct.

The Terminal `nym` command shows the mixnet client: `nym: gateway <address>` or `nym: client up, no gateway yet`, then a `topology:` line reading `ready`, `missing`, `expired`, `clock out of range` or `untrusted authority`. With no mixnet client on this boot it prints `nym: capsule not running`.

```
nym
```

Not tested in this release.

## How a connection finds its way

```mermaid
flowchart LR
    app["Program"] --> route["nonos_route_link"]
    route --> socks["net.socks5"]
    socks --> nym["net.nym"]
    route --> anon["net.anon"]
    route --> sockets["net.sockets"]
    nym --> core["net.core"]
    anon --> core
    sockets --> core
    core --> nic["network card driver"]
```

Every program that opens its own connections asks one library, `nonos_route_link`, which network to use. It sends a Nym stream to `net.socks5`, the SOCKS5 front of the mixnet, which resolves only `net.nym` and never a direct socket. It sends a Tor stream to `net.anon`, and a Direct one to `net.sockets`. All three reach the wire through `net.core` and the network card driver; see [Wi-Fi and networking](wifi-and-networking.md).

## Which programs follow the choice

| Program | What it does |
|---|---|
| Browser | Starts on the default when it opens; its own network panel changes that for its later requests. A `.onion` address always goes through Tor. See [The Browser](browser.md#which-network-a-page-leaves-through). |
| Terminal `curl`, `git clone`, `git push` | Follow the default. |
| Terminal `ping`, `nslookup`, `push` | Run only when Direct is the default. Otherwise they print why and send nothing. |
| Terminal `pull` | Direct when that is the default; over Tor otherwise, as model downloads go. With Tor not running it prints why and sends nothing. |
| Wallet | Never Direct. Under a Direct default it uses Nym, or Tor when Nym is not running. |
| The NOX Shield of Wallet | Only Nym or Tor, as the default names them. Under a Direct default it does not connect. |
| Qwen model downloads | Over Tor, whatever the default. You can choose Direct for one download. |
| Linux package installs | Over Tor, whatever the default, except a mirror on a private address, which is dialled directly. |
| Linux programs run with `linux` | No connection off the machine. |

In more detail:

- Under Nym, `ping example.com` prints `ping: the chosen network is the Nym mixnet, which is anonymous; ICMP cannot cross it and would leave directly, so nothing was sent`.
- The wallet turns a Direct default into Nym, or Tor. The RPC node then sees which address is asked about, never which machine asks. See [Wallet](wallet.md).
- The streams of the shield take the default as it is and refuse Direct.
- Installs go over Tor. The reason the code gives is that Nym exits rotate and end a long stream part way. A download waits up to three minutes for Tor to build its first circuit. `qwen get --direct` in the Terminal, or `d` in the Marketplace, downloads one Qwen tier directly instead, and the mirror then sees the address of this machine. See [Local AI](local-ai.md).
- A Linux package mirror named by an address in 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16 or 169.254.0.0/16 is on your own network and is dialled directly. The shipped catalogue lists no Linux packages, so this applies only to a build that names such a mirror.
- The Settings note under `Default network` says it is what "Qwen downloads take", and a comment in the source says installs cross the mixnet. Both are older than the rules above: downloads go over Tor.
- A Linux program started from the Terminal runs in a role the kernel spawns without the Network [capability](../overview/glossary-boot-root-record.md#capability). It can still use loopback and Unix sockets inside its own family. See [Linux programs](linux-programs.md).

## How names are looked up

- Direct: names are looked up in the clear by `net.dns`, which on the desktop is `net.core`, at the DNS servers the DHCP lease named. There is no other resolver, and no DNS over TLS or HTTPS.
- Nym: the host name travels unresolved inside the SOCKS5 CONNECT; the exit resolves it.
- Tor: the host name travels inside the BEGIN cell of the stream to the exit, which resolves it. `net.anon` does no lookup of its own.
- `.onion` addresses never leave the Tor network: the address is the key of the service, and no lookup is made for it.
- The first contact of the Nym client, the directory at `validator.nymtech.net`, is reached at an address pinned in the image and never looked up.
- A capsule built on Rust `std` looks names up through `net.dns` and opens plain sockets whatever the default, so none of the above holds for it. No program in the image opens its connections through `std`; see [Rust std for capsules](../userland/libc.md#rust-std-for-capsules).

## What each network protects, and what it does not

Nym mixnet:

- The destination sees a Nym exit, not this machine.
- The client makes a new identity every boot and keeps none, so a gateway cannot link two boots by the identity of the client. It still sees the address of this machine.
- The directory fetch goes to `validator.nymtech.net` over TLS, before any mixnet exists. Your local network and that server see that this machine uses Nym.
- Cover traffic is sent only when a program asks for it, through a socket option on a `net.sockets` mixnet socket. The client sends none on its own timer, and `net.socks5`, which carries the browser and `nonos_route_link` Nym streams, never asks. So cover traffic does not hide the volume and timing of your traffic.
- The exit learns the host name you connect to. It sees the content too unless the program uses TLS.

Tor:

- Circuits always have three hops.
- The directory comes from the nine directory authorities of Tor, fetched over plain HTTP from the DirPort of each one; a consensus needs more than half of their signatures, five of nine, as the client of Tor requires. Your local network and the authorities see that this machine uses Tor. The client bootstraps of Tor from fallback relays over their ORPort before it asks an authority; `net.anon` does not do that yet.
- One guard is kept until it fails three times. `net.anon` holds no FileSystem capability and writes nothing, so no guard survives a reboot.
- Someone who watches both this machine and the destination at once can match the traffic by timing.
- The exit learns the host name, and the content unless the program uses TLS.

Direct:

- Protects nothing beyond what the TLS protects of each program. Names are looked up in the clear.
- `net.nym` and `net.anon` still run. Both start on every boot that runs the network, whatever the choice, and reach for a gateway or fetch a directory and build a circuit while idle. Your local network sees that this machine runs Nym and Tor under every choice.

Reads wait longer on purpose through the two anonymity networks: a reader waits 60 seconds for the next bytes through Nym and 30 seconds through Tor.

## What the kernel does not do

The kernel does not enforce the choice. It requires the Network capability to reach `net.sockets`, `net.nym`, `net.anon`, `net.socks5` and the other network services, but it does not check which one a [capsule](../overview/glossary-boot-root-record.md#capsule) uses. Each program keeps the choice through `nonos_route_link`.

## What is tested

The host tests of this path pass on this commit: `route_link_proofs` (73 tests), `capsule_socks5_proofs` (136), `nym_topology_proofs` (25), `nym_reply_proofs` (64), `anon_ntor_proofs` (248), `anon_onion_proofs` (68), `anon_link_proofs` (14) and `net_anon_proofs` (2). A booted image carrying traffic through a live Nym gateway or a live Tor circuit is not tested in this release.

## Where this comes from

- The three choices
  - The labels: `ROUTE_LABELS` in [`userland/policy_proto/src/route.rs:35`](../../userland/policy_proto/src/route.rs#L35 "ROUTE_LABELS"); Nym listed first at setup: `ROUTES` in [`userland/capsule_setup_wizard/src/render/screens/route.rs:17`](../../userland/capsule_setup_wizard/src/render/screens/route.rs#L17 "ROUTES"); the words of setup: `WHY` in [`userland/capsule_setup_wizard/src/render/screens/route.rs:21-37`](../../userland/capsule_setup_wizard/src/render/screens/route.rs#L21-L37 "WHY").
  - A missing or unknown value read as Nym: `pick` in [`userland/nonos_route_link/src/pick.rs:116-124`](../../userland/nonos_route_link/src/pick.rs#L116-L124 "pick").
- Switch networks
  - Read again for each connection: `chosen` in [`userland/nonos_route_link/src/chosen.rs:30-33`](../../userland/nonos_route_link/src/chosen.rs#L30-L33 "chosen"); read once by the browser: `from_system_default` in `userland/capsule_browser/src/browser/net/mixnet/system_default.rs`.
  - The refusal when Nym is down: `NYM_DOWN` in [`userland/nonos_route_link/src/pick.rs:43`](../../userland/nonos_route_link/src/pick.rs#L43 "NYM_DOWN").
- How a connection finds its way
  - `net.socks5` resolves only `net.nym`: `run` in `userland/capsule_socks5/src/setup.rs:27-38`.
- Which programs follow the choice
  - The direct-only commands: `direct_refused` in [`userland/nonos_route_link/src/direct_only.rs:33-41`](../../userland/nonos_route_link/src/direct_only.rs#L33-L41 "direct_refused"); the wallet: `for_wallet` and `private_only` in [`userland/nonos_route_link/src/pick.rs:84-91`](../../userland/nonos_route_link/src/pick.rs#L84-L91 "private_only").
  - The shield: `anonymous_route` in `userland/shield_core/src/net/tor/stream.rs`; installs over Tor: `for_installs` and `install_route` in [`userland/nonos_route_link/src/pick.rs:58-63`](../../userland/nonos_route_link/src/pick.rs#L58-L63 "install_route").
  - Mirrors on a private address: `is_local` in `userland/capsule_linux/src/linux/net/route.rs`; the older comment on installs: `userland/policy_proto/src/route.rs`.
- How names are looked up
  - The `.onion` addresses: `is_onion` and `for_host` in [`userland/nonos_route_link/src/pick.rs:103-126`](../../userland/nonos_route_link/src/pick.rs#L103-L126 "for_host"); the pinned directory address: `API_HOST` and `API_ADDRESSES` in [`userland/capsule_net_nym/src/directory_sync/live.rs:33-39`](../../userland/capsule_net_nym/src/directory_sync/live.rs#L33-L39 "API_ADDRESSES").
- What each network protects, and what it does not
  - Three hops: `HOPS` in [`userland/capsule_net_anon/src/protocol/limits.rs:61`](../../userland/capsule_net_anon/src/protocol/limits.rs#L61 "CIRCUIT_FAILURES_MAX"); the nine authorities: `AUTHORITIES` in `userland/capsule_net_anon/src/directory/authority/list.rs`; five of nine signatures: `REQUIRED_SIGNATURES` in `userland/capsule_net_anon/src/directory/authority/types.rs`; one guard: `GUARD_ATTEMPTS` in [`userland/capsule_net_anon/src/manager/guard.rs:27`](../../userland/capsule_net_anon/src/manager/guard.rs#L27 "GUARD_ATTEMPTS").
  - Nym and Tor run under every choice: `spawn` in `src/userspace/init/spawn_plan/network/spawn.rs`, `idle` in `userland/capsule_net_anon/src/server/idle.rs`; the longer read waits: `patience_ms` in [`userland/nonos_route_link/src/patience.rs:43-49`](../../userland/nonos_route_link/src/patience.rs#L43-L49 "patience_ms").
- What the kernel does not do
  - The Network capability for the network services: `NETWORK_SERVICES` in [`src/services/registry/policy.rs:26-38`](../../src/services/registry/policy.rs#L26-L38 "NETWORK_SERVICES").

## See also

- [Wi-Fi and networking](wifi-and-networking.md)
- [The Browser](browser.md)
- [Wallet](wallet.md)
- [Local AI](local-ai.md)
- [Settings](settings.md)
- [What NONOS protects against](../security/protections-and-limits.md)
- [Threat model](../overview/threat-model.md)
