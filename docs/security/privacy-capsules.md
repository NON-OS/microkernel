# Privacy: The capsules that hold Network

Part of [Privacy](privacy.md).

The kernel serves the network services only to a capsule holding the Network
capability ([`NETWORK_SERVICES`](../../src/services/registry/policy.rs#L26 "NETWORK_SERVICES")). These are
the capsules whose `Capsule.mk` asks for it. Network alone would let a capsule
send to every network service; each capsule signed manifest also names the
services it may send to (`CAPSULE_IPC_PEERS`, INT-2026-001), and the kernel
refuses a send to any other with a `[CAP-DENY]` line
([`admits_send`](../../src/services/registry/peers_signed.rs#L66-L79 "admits_send")). The last column is that list
network services, which the kernel enforces. `nonos-ci/ipc_peers.py` derives
each list from the capsule code and fails the static checks when the code
names a service its list leaves out ([`nonos-ci/ipc_peers.py:244`](../../nonos-ci/ipc_peers.py#L244 "main"));
a capsule built with std also lists the three names nonos-std uses (`net.dns`,
`net.sockets`, `vfs_pool`, [`nonos-ci/ipc_peers.py:53`](../../nonos-ci/ipc_peers.py#L53 "STD_DIR")). A
production image enforces the lists once its manifests are re-sealed; until
then its v3 manifests are refused at spawn. The boot menu `Air-Gapped`,
`Safe Mode` and `Recovery` take it from all of them.

| Capsule | Why it holds Network | In the desktop image | Network services it may send to |
|---|---|---|---|
| `capsule_net_core` | The network stack: DHCP, ARP, IP, TCP, UDP and lookups | yes | `net.anon`, `net.dhcp.client`, `net.dns`, `net.ip`, `net.nym`, `net.sockets`, `net.tcp`, `net.udp` ([peers](../../userland/capsule_net_core/Capsule.mk#L27 "CAPSULE_IPC_PEERS")) |
| `capsule_net_sockets` | The socket service programs open connections through | yes | `net.dns`, `net.nym`, `net.tcp`, `net.udp` |
| `capsule_net_nym` | The Nym mixnet client | yes | `net.anon`, `net.dhcp.client`, `net.dns`, `net.sockets`, `net.tcp` ([peers](../../userland/capsule_net_nym/Capsule.mk#L19 "CAPSULE_IPC_PEERS")) |
| `capsule_net_anon` | The Tor onion client | yes | `net.dns`, `net.nym`, `net.sockets`, `net.tcp` ([peers](../../userland/capsule_net_anon/Capsule.mk#L32 "CAPSULE_IPC_PEERS")) |
| `capsule_socks5` | The SOCKS5 front of the mixnet; its streams go to `net.nym`, and the kernel holds it to the list here, which adds the two names its std runtime uses | yes | `net.dns`, `net.nym`, `net.sockets` ([peers](../../userland/capsule_socks5/Capsule.mk#L20 "CAPSULE_IPC_PEERS")) |
| `capsule_browser` | Fetches the pages you open | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` ([peers](../../userland/capsule_browser/Capsule.mk#L24 "CAPSULE_IPC_PEERS")) |
| `capsule_terminal` | `curl`, `git`, `ping` and the market commands you type | yes | `net.anon`, `net.dhcp.client`, `net.dns`, `net.ip`, `net.nym`, `net.sockets`, `net.socks5`, `net.tcp` ([peers](../../userland/capsule_terminal/Capsule.mk#L40 "CAPSULE_IPC_PEERS")) |
| `capsule_wallet_nonos` | Reads balances and sends what you sign, over Nym or Tor | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` ([peers](../../userland/capsule_wallet_nonos/Capsule.mk#L23 "CAPSULE_IPC_PEERS")) |
| `capsule_shield` | The NOX Shield pool and chain requests, over Nym or Tor | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` ([peers](../../userland/capsule_shield/Capsule.mk#L36 "CAPSULE_IPC_PEERS")) |
| `capsule_model_fetch` | Downloads a Qwen model you ask for | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` ([peers](../../userland/capsule_model_fetch/Capsule.mk#L31 "CAPSULE_IPC_PEERS")) |
| `capsule_audio_player` | Downloads a song you ask Music for | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` ([peers](../../userland/capsule_audio_player/Capsule.mk#L20 "CAPSULE_IPC_PEERS")) |
| `capsule_cpython` | The Python `socket` module, for a script you run with `cpython`, over net.sockets | yes | `net.dns`, `net.sockets` ([`userland/capsule_cpython/Capsule.mk:39`](../../userland/capsule_cpython/Capsule.mk#L39 "CAPSULE_IPC_PEERS")) |
| `capsule_libc_test` | the socket tests of the C library conformance suite, when you run `libc-test`, over net.sockets | yes | `net.dns`, `net.sockets` ([peers](../../userland/capsule_libc_test/Capsule.mk#L44 "CAPSULE_IPC_PEERS")) |
| `capsule_settings` | Reads the DHCP lease and Wi-Fi state to show them | yes | `net.dhcp.client`, `net.dns`, `net.nym`, `net.sockets` |
| `capsule_desktop_shell` | Reads the DHCP lease for the online mark of the top bar | yes | `net.dhcp.client`, `net.dns`, `net.sockets` ([peers](../../userland/capsule_desktop_shell/Capsule.mk#L43 "CAPSULE_IPC_PEERS")) |
| `capsule_linux` | Its install role, for the package mirror | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` ([peers](../../userland/capsule_linux/Capsule.mk#L62 "CAPSULE_IPC_PEERS")) |
| `capsule_net_l2` | the link layer of the older stack; not built with `net_core` | no | `net.dhcp.client`, `net.dns`, `net.ip`, `net.sockets` ([peers](../../userland/capsule_net_l2/Capsule.mk#L19 "CAPSULE_IPC_PEERS")) |
| `capsule_net_ip` | the IP layer of the older stack | no | `net.dhcp.client`, `net.dns`, `net.l2`, `net.sockets`, `net.tcp`, `net.udp` ([peers](../../userland/capsule_net_ip/Capsule.mk#L20 "CAPSULE_IPC_PEERS")) |
| `capsule_net_udp` | the UDP of the older stack | no | `net.dns`, `net.ip`, `net.sockets` ([peers](../../userland/capsule_net_udp/Capsule.mk#L17 "CAPSULE_IPC_PEERS")) |
| `capsule_net_tcp` | the TCP of the older stack | no | `net.dns`, `net.ip`, `net.sockets` ([peers](../../userland/capsule_net_tcp/Capsule.mk#L20 "CAPSULE_IPC_PEERS")) |
| `capsule_net_dhcp` | the DHCP client of the older stack | no | `net.dns`, `net.ip`, `net.l2`, `net.sockets` ([peers](../../userland/capsule_net_dhcp/Capsule.mk#L24 "CAPSULE_IPC_PEERS")) |
| `capsule_net_dns` | the resolver of the older stack | no | `net.dhcp.client`, `net.sockets`, `net.udp` ([peers](../../userland/capsule_net_dns/Capsule.mk#L17 "CAPSULE_IPC_PEERS")) |
| `capsule_net_ntp` | Clock sync, only in the `microkernel-net-ntp` build | no | `net.anon`, `net.dns`, `net.sockets`, `net.socks5`, `net.udp` ([peers](../../userland/capsule_net_ntp/Capsule.mk#L19 "CAPSULE_IPC_PEERS")) |
| `capsule_nsh_front` | Listens for nsh/1, the remote shell, and serves one client at a time, in the server profile (`nonos-server`) alone; it holds no host secret | no | `net.anon`, `net.dns`, `net.ip`, `net.sockets`, `net.socks5` ([peers](../../userland/capsule_nsh_front/Capsule.mk#L26 "CAPSULE_IPC_PEERS")) |
| `capsule_nox_settle` | The settlement worker, in no desktop build | no | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` ([peers](../../userland/capsule_nox_settle/Capsule.mk#L29 "CAPSULE_IPC_PEERS")) |
| `capsule_prove_fetch` | Fetches for the app store and market index, in no desktop build | no | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` ([peers](../../userland/capsule_prove_fetch/Capsule.mk#L31 "CAPSULE_IPC_PEERS")) |
| `capsule_spawn_proof` | The std::process test: the timeouts of a UDP socket, TCP streams from the host of a peer QEMU runs at `10.0.2.2`, which it skips when no peer answers, and one HEAD request to `example.com` by name, over whatever route is chosen (through Tor or Nym by name off Direct), which it skips when no network is up. Only a development seal enrolls it | no | `net.dns`, `net.sockets` ([`userland/capsule_spawn_proof/Capsule.mk:43`](../../userland/capsule_spawn_proof/Capsule.mk#L43 "CAPSULE_IPC_PEERS")) |
| `capsule_go_tests` | Runs the tests of the Go standard library, its net packages' among them. Only a development seal enrolls it | no | `net.dns`, `net.sockets` ([peers](../../userland/capsule_go_tests/Capsule.mk#L48 "CAPSULE_IPC_PEERS")) |
| `capsule_city` | the Agora of the City: greetings, visits and messages to other cities, over `net.nym`. Its code names no other network service, which a host test holds it to (`city_proofs/tests/frames/egress.rs`), and the kernel holds it to the list here. Only a development seal enrolls it | no | `net.dns`, `net.nym`, `net.sockets` ([peers](../../userland/capsule_city/Capsule.mk#L26 "CAPSULE_IPC_PEERS")) |
| `capsule_go_proof` | The Go port bring-up proof: its socket and lookup checks talk to an echo server the QEMU host runs. Only a development seal enrolls it | no | `net.dns`, `net.sockets` ([peers](../../userland/capsule_go_proof/Capsule.mk#L42 "CAPSULE_IPC_PEERS")) |
| `capsule_recon_probe` | Sends one HTTP GET to each address a signed scope file allows, for authorised testing; built only with `nonos-capsule-recon-probe`, which no standard image turns on | no | `net.dns`, `net.sockets` ([peers](../../userland/capsule_recon_probe/Capsule.mk#L46 "CAPSULE_IPC_PEERS")) |
| `capsule_records` | The platform-records probe of the `records` profile: TCP over the `net.sockets` loopback at `127.0.0.1`, and to the throughput sink `tools/nonos-records` runs on the QEMU host at `10.0.2.2` port 5201. It reaches nothing past the QEMU host. Only a development seal enrolls it | no | `net.sockets` ([peers](../../userland/capsule_records/Capsule.mk#L31 "CAPSULE_IPC_PEERS")) |
| `capsule_tokio_smoke` | A runtime test for one test build | no | `net.dns`, `net.sockets` ([peers](../../userland/capsule_tokio_smoke/Capsule.mk#L33 "CAPSULE_IPC_PEERS")) |

The copy of the kernel itself of each grant is in `src/userspace/<capsule>/spawn.rs`,
and `python3 scripts/cap_audit.py --strict` holds it to `Capsule.mk`
([`scripts/cap_audit.py:328`](../../scripts/cap_audit.py#L328 "strict_failures")).

Only `capsule_linux` install role holds Network, for the mirror a package
comes from ([`extra_caps`](../../src/userspace/capsule_linux/roles.rs#L46 "extra_caps")). Every Linux run starts
without it. A run whose program policy names the Tor network
(`NET_ANON`), or whose Terminal box names destinations, reaches out only
through net.anon and net.socks5, the only network services the kernel lets a
ForeignExec holder without Network reach
([`admits_foreign`](../../src/services/registry/policy.rs#L72-L78 "admits_foreign")),
and each serves the run only once it has granted it on what the kernel
reports (`userland/capsule_linux/design/network-grant.md`). So it goes over
Nym or Tor, never Direct.
