# 9. Networking and privacy routes

Every connection a NONOS program makes leaves through the network the person
chose, except as the table in 9.1 says: the Nym mixnet, Tor, or, on a
development build only, Direct. A
release build has no Direct to choose. A stored Direct, an unknown choice or
a policy store that does not answer is taken as the Nym mixnet, never as
Direct. When the chosen network is not running, the connection is refused
with the reason; no failure on one network is answered by trying another.

## 9.1 How a route is picked

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    a["program in ring 3<br/>connect(host, port)"]:::ring3
    s["net.sockets<br/>route of the app, else the default"]:::ring3
    p["pick<br/>choice, net.socks5 port, net.anon port"]:::trusted
    n["net.socks5 and net.nym<br/>Nym mixnet"]:::ring3
    t["net.anon<br/>Tor"]:::ring3
    d["Direct<br/>development build only"]:::ring3
    tcp["net.core<br/>clear only on Direct, else only for net.nym and net.anon"]:::ring3
    x["no route<br/>refused with the reason"]:::refused
    a --> s
    s --> p
    p -->|"Nym, port registered"| n
    p -->|"Tor, or a .onion host off Direct"| t
    p -->|"Direct stored, feature built"| d
    p -->|"chosen network not running"| x
    n --> tcp
    t --> tcp
    d --> tcp
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

`nonos_route_choice` is the only code that reads the stored choice. It maps
the byte to Nym, Tor or Direct, and maps Direct to Nym in a build without
the `direct-route` feature, which only development capsules carry
([`choice.rs:56`](../userland/route_choice/src/choice.rs#L56 "choice")).
net.sockets gives an app whose grant names its own network, Nym or Tor,
that network over the default ([`app.rs:28`](../userland/route_choice/src/app.rs#L28 "choice_for")).
`pick` takes nothing but the choice and the ports of net.socks5 and
net.anon, so a refusal heard elsewhere cannot change it
([`pick.rs:115`](../userland/nonos_route_link/src/pick.rs#L115 "pick")).

| Who | Route |
|---|---|
| a native program | `pick` on its choice; a `.onion` host only over Tor, through net.anon, whatever the choice, refused while net.anon is not running ([`pick.rs:102`](../userland/nonos_route_link/src/pick.rs#L102 "for_host")); on Direct net.sockets hands a name to net.dns ([`host_target.rs:54`](../userland/capsule_net_sockets/src/server/handlers/connect/host_target.rs#L54 "resolve(host)")), which answers a `.onion` name NXDOMAIN before any query ([`resolve_common.rs:40`](../userland/capsule_net_dns/src/server/handlers/resolve_common.rs#L40 "onion(name)")) |
| a wallet reading a chain | never Direct: a Direct default goes over Nym, else Tor, else nothing is read ([`pick.rs:83`](../userland/nonos_route_link/src/pick.rs#L83 "private_only")) |
| an install download | Tor; a download the person asks to take direct leaves directly only on a development build set to Direct ([`pick.rs:58`](../userland/nonos_route_link/src/pick.rs#L58 "install_route")) |
| a Linux guest | Nym or Tor; a Direct default goes over Nym, and an unread default waits ([`guest_route.rs:63`](../userland/capsule_linux/src/linux/net/guest_route.rs#L63 "path")) |

A guest stream waits for a network that has not registered, asking once a
second, and is refused with ENETUNREACH after 45 s
([`bounds.rs:51`](../userland/nonos_route_link/src/bounds.rs#L51 "OPEN_MS")).

## 9.2 What leaves only directly

A time server over UDP, an ICMP echo and a name looked up in the clear cross
no anonymity network, so each names this machine to whoever answers. They
go only when the choice is Direct; net.core refuses them for every caller
([`send.rs:35`](../userland/capsule_net_core/src/server/handlers/udp/send.rs#L35 "clear_send_allowed")).
A UDP port bound on Direct is unbound once the route moves off it, and
its owner reads nothing more from it
([`reap.rs:62`](../userland/capsule_net_core/src/server/reap.rs#L62 "clear_send_allowed")).
net.dns refuses a lookup off Direct with `E_NOT_DIRECT` before anything is
sent ([`userland/capsule_net_core/src/server/handlers/dns/resolve_a.rs:40`](../userland/capsule_net_core/src/server/handlers/dns/resolve_a.rs#L40 "clear_lookup_allowed")),
and net.ntp, where it ships, binds no port until it may ask
([`run.rs:35`](../userland/capsule_net_ntp/src/run.rs#L35 "run")).

## 9.3 What the kernel and the personality hold

- The eleven network services, from net.core to net.socks5, admit only a
  capsule that holds `Network`
  ([`policy.rs:26`](../src/services/registry/policy.rs#L26 "NETWORK_SERVICES")).
  A Linux guest without `Network` reaches only net.anon and net.socks5
  ([`policy.rs:72`](../src/services/registry/policy.rs#L72 "admits_foreign")).
- A boot profile with no network removes `Network` from every capsule at
  spawn ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:59`](../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L59 "caps")).
- A guest internet socket without its grant gets EACCES
  ([`socket.rs:38`](../userland/capsule_linux/src/linux/net/socket.rs#L38 "refuse")),
  `SOCK_RAW` gets EPERM
  ([`socket_kind.rs:43`](../userland/capsule_linux/src/linux/net/socket_kind.rs#L43 "SOCK_RAW")),
  and a stream to a destination its manifest does not list gets ENETUNREACH
  ([`out.rs:52`](../userland/capsule_linux/src/linux/net/connect/out.rs#L52 "ENETUNREACH")).

## 9.4 Limits

- The route is chosen in ring 3. net.core, which serves net.tcp, net.udp,
  net.ip and net.dns, refuses a clear connect or datagram off Direct to all
  but the transport of the chosen route: net.nym on Nym, net.anon on Tor
  ([`gate.rs:91`](../userland/capsule_net_core/src/listeners/gate.rs#L91 "connect_allowed"));
  the kernel bounds only who holds `Network`.
- Nym and Tor hide this machine from the far end, not which network it
  uses: directory fetches and DHCP, which sends no hostname, leave in the
  clear on every route. They do not hide what a program sends inside the
  stream.
- On a development build, Direct names this machine to every contact, and
  the dev-mirror relay of the host is dialled directly on any route.
  So is the RPC of the local test chain: net.sockets lets a stream to
  exactly `DEVNET_RPC_AT`, port 443, leave directly whatever network was chosen
  ([`route_chosen.rs:42`](../userland/capsule_net_sockets/src/server/handlers/route_chosen.rs#L42 "connect_way"),
  [`devnet.rs:50`](../userland/nonos_route_link/src/devnet.rs#L50 "is_devnet_rpc_at")),
  the address the boot lane forwards to the node on the host, and net.core
  answers it and keeps the connection open off Direct as it does the relay
  ([`lane_exempt.rs:31`](../userland/capsule_net_core/src/listeners/lane_exempt.rs#L31 "lane_exempt")).
  The lab server of the recon probe is the other: net.sockets lets a stream
  to exactly the QEMU host, `LAB_AT`, at port 18082 leave directly
  ([`lab_route.rs:34`](../userland/capsule_net_sockets/src/server/handlers/lab_route.rs#L34 "lab_way")),
  and no other port or private address, and net.core answers that stream
  and keeps it open off Direct in the same build
  ([`lane_exempt.rs:58`](../userland/capsule_net_core/src/listeners/lane_exempt.rs#L58 "lab_server")).
  A release build of either has no such exception.
- More: [anonymity transports](security/anonymity-transports.md),
  [privacy guarantees](security/privacy-guarantees.md).

## 9.5 Check it yourself

```
grep -c "direct-route" tools/nix/capsules-dev.json   # 18 development capsules
grep -n "pub fn pick" -A10 userland/nonos_route_link/src/pick.rs
grep -n "DIRECT" -A1 userland/route_choice/src/choice.rs
```
