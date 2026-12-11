# Privacy: The capsules that hold Network

Part of [Privacy](privacy.md).

The kernel serves the network services only to a capsule holding the Network
capability (`NETWORK_SERVICES` in `src/services/registry/policy.rs`). These are
the capsules whose `Capsule.mk` asks for it. Network alone would let a capsule
send to every network service; each capsule signed manifest also names the
services it may send to (`CAPSULE_IPC_PEERS`, INT-2026-001), and the kernel
refuses a send to any other with a `[CAP-DENY]` line
(`src/services/registry/peers_signed.rs`). The last column is that list
network services, which the kernel enforces. `nonos-ci/ipc_peers.py` derives
each list from the capsule code and fails the static checks when the code
names a service its list leaves out; a capsule built with std also lists the
three names nonos-std uses (`net.dns`, `net.sockets`, `vfs_pool`). A
production image enforces the lists once its manifests are re-sealed; until
then its v3 manifests are refused at spawn. The boot menu `Air-Gapped`,
`Safe Mode` and `Recovery` take it from all of them.

| Capsule | Why it holds Network | In the desktop image | Network services it may send to |
|---|---|---|---|
| `capsule_net_core` | The network stack: DHCP, ARP, IP, TCP, UDP and lookups | yes | `net.anon`, `net.dhcp.client`, `net.dns`, `net.ip`, `net.nym`, `net.sockets`, `net.tcp`, `net.udp` |
| `capsule_net_sockets` | The socket service programs open connections through | yes | `net.dns`, `net.nym`, `net.tcp`, `net.udp` |
| `capsule_net_nym` | The Nym mixnet client | yes | `net.anon`, `net.dhcp.client`, `net.dns`, `net.sockets`, `net.tcp` |
| `capsule_net_anon` | The Tor onion client | yes | `net.dns`, `net.nym`, `net.sockets`, `net.tcp` |
| `capsule_socks5` | The SOCKS5 front of the mixnet; its streams go to `net.nym`, and the kernel holds it to the list here, which adds the two names its std runtime uses | yes | `net.dns`, `net.nym`, `net.sockets` |
| `capsule_browser` | Fetches the pages you open | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` |
| `capsule_terminal` | `curl`, `git`, `ping` and the market commands you type | yes | `net.anon`, `net.dhcp.client`, `net.dns`, `net.ip`, `net.nym`, `net.sockets`, `net.socks5`, `net.tcp` |
| `capsule_wallet_nonos` | Reads balances and sends what you sign, over Nym or Tor | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` |
| `capsule_shield` | The NOX Shield pool and chain requests, over Nym or Tor | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` |
| `capsule_model_fetch` | Downloads a Qwen model you ask for | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` |
| `capsule_audio_player` | Downloads a song you ask Music for | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` |
| `capsule_cpython` | The Python `socket` module, for a script you run with `cpython`, over net.sockets | yes | `net.dns`, `net.sockets` |
| `capsule_libc_test` | the socket tests of the C library conformance suite, when you run `libc-test`, over net.sockets | yes | `net.dns`, `net.sockets` |
| `capsule_settings` | Reads the DHCP lease and Wi-Fi state to show them | yes | `net.dhcp.client`, `net.dns`, `net.nym`, `net.sockets` |
| `capsule_desktop_shell` | Reads the DHCP lease for the online mark of the top bar | yes | `net.dhcp.client`, `net.dns`, `net.sockets` |
| `capsule_linux` | Its install role, for the package mirror | yes | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` |
| `capsule_net_l2` | the link layer of the older stack; not built with `net_core` | no | `net.dhcp.client`, `net.dns`, `net.ip`, `net.sockets` |
| `capsule_net_ip` | the IP layer of the older stack | no | `net.dhcp.client`, `net.dns`, `net.l2`, `net.sockets`, `net.tcp`, `net.udp` |
| `capsule_net_udp` | the UDP of the older stack | no | `net.dns`, `net.ip`, `net.sockets` |
| `capsule_net_tcp` | the TCP of the older stack | no | `net.dns`, `net.ip`, `net.sockets` |
| `capsule_net_dhcp` | the DHCP client of the older stack | no | `net.dns`, `net.ip`, `net.l2`, `net.sockets` |
| `capsule_net_dns` | the resolver of the older stack | no | `net.dhcp.client`, `net.sockets`, `net.udp` |
| `capsule_net_ntp` | Clock sync, only in the `microkernel-net-ntp` build | no | `net.anon`, `net.dns`, `net.sockets`, `net.socks5`, `net.udp` |
| `capsule_nsh_front` | Listens for nsh/1, the remote shell, and serves one client at a time, in the server profile (`nonos-server`) alone; it holds no host secret | no | `net.anon`, `net.dns`, `net.ip`, `net.sockets`, `net.socks5` |
| `capsule_nox_settle` | The settlement worker, in no desktop build | no | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` |
| `capsule_prove_fetch` | Fetches for the app store and market index, in no desktop build | no | `net.anon`, `net.dns`, `net.sockets`, `net.socks5` |
| `capsule_spawn_proof` | The std::process test: the timeouts of a UDP socket, TCP streams from the host of a peer QEMU runs at `10.0.2.2`, which it skips when no peer answers, and one HEAD request to `example.com` by name, over whatever route is chosen (through Tor or Nym by name off Direct), which it skips when no network is up. Only a development seal enrolls it | no | `net.dns`, `net.sockets` |
| `capsule_go_tests` | Runs the tests of the Go standard library, its net packages' among them. Only a development seal enrolls it | no | `net.dns`, `net.sockets` |
| `capsule_city` | the Agora of the City: greetings, visits and messages to other cities, over `net.nym`. Its code names no other network service, which a host test holds it to (`city_proofs/tests/frames/egress.rs`), and the kernel holds it to the list here. Only a development seal enrolls it | no | `net.dns`, `net.nym`, `net.sockets` |
| `capsule_go_proof` | The Go port bring-up proof: its socket and lookup checks talk to an echo server the QEMU host runs. Only a development seal enrolls it | no | `net.dns`, `net.sockets` |
| `capsule_recon_probe` | Sends one HTTP GET to each address a signed scope file allows, for authorised testing; built only with `nonos-capsule-recon-probe`, which no standard image turns on | no | `net.dns`, `net.sockets` |
| `capsule_records` | The platform-records probe of the `records` profile: TCP over the `net.sockets` loopback at `127.0.0.1`, and to the throughput sink `tools/nonos-records` runs on the QEMU host at `10.0.2.2` port 5201. It reaches nothing past the QEMU host. Only a development seal enrolls it | no | `net.sockets` |
| `capsule_tokio_smoke` | A runtime test for one test build | no | `net.dns`, `net.sockets` |

The copy of the kernel itself of each grant is in `src/userspace/<capsule>/spawn.rs`,
and `scripts/cap_audit.py --strict` holds it to `Capsule.mk`.

Only `capsule_linux` install role holds Network, for the mirror a package
comes from (`src/userspace/capsule_linux/roles.rs`). Every Linux run starts
without it. A run whose program policy names the Tor network
(`NET_ANON`), or whose Terminal box names destinations, reaches out only
through net.anon and net.socks5, the only network services the kernel lets a
ForeignExec holder without Network reach (`src/services/registry/policy.rs`),
and each serves the run only once it has granted it on what the kernel
reports (`userland/capsule_linux/design/network-grant.md`). So it goes over
Nym or Tor, never Direct.
