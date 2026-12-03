# Privacy: The capsules that hold Network

Part of [Privacy](privacy.md).

The kernel serves the network services only to a capsule holding the Network
capability (`NETWORK_SERVICES` in `src/services/registry/policy.rs`). These are
the capsules whose `Capsule.mk` asks for it. The boot menu's `Air-Gapped`,
`Safe Mode` and `Recovery` take it from all of them.

| Capsule | Why it holds Network | In the desktop image |
|---|---|---|
| `capsule_net_core` | The network stack: DHCP, ARP, IP, TCP, UDP and lookups | yes |
| `capsule_net_sockets` | The socket service programs open connections through | yes |
| `capsule_net_nym` | The Nym mixnet client | yes |
| `capsule_net_anon` | The Tor onion client | yes |
| `capsule_socks5` | The SOCKS5 front of the mixnet, which reaches only `net.nym` | yes |
| `capsule_browser` | Fetches the pages you open | yes |
| `capsule_terminal` | `curl`, `git`, `ping` and the market commands you type | yes |
| `capsule_wallet_nonos` | Reads balances and sends what you sign, over Nym or Tor | yes |
| `capsule_shield` | The NOX Shield's pool and chain requests, over Nym or Tor | yes |
| `capsule_model_fetch` | Downloads a Qwen model you ask for | yes |
| `capsule_audio_player` | Downloads a song you ask Music for | yes |
| `capsule_cpython` | Python's `socket` module, for a script you run with `cpython`, over net.sockets | yes |
| `capsule_libc_test` | The C library conformance suite's socket tests, when you run `libc-test`, over net.sockets | yes |
| `capsule_settings` | Reads the DHCP lease and Wi-Fi state to show them | yes |
| `capsule_desktop_shell` | Reads the DHCP lease for the top bar's online mark | yes |
| `capsule_linux` | Its install role, for the package mirror | yes |
| `capsule_net_l2` | The older stack's link layer; not built with `net_core` | no |
| `capsule_net_ip` | The older stack's IP layer | no |
| `capsule_net_udp` | The older stack's UDP | no |
| `capsule_net_tcp` | The older stack's TCP | no |
| `capsule_net_dhcp` | The older stack's DHCP client | no |
| `capsule_net_dns` | The older stack's resolver | no |
| `capsule_net_ntp` | Clock sync, only in the `microkernel-net-ntp` build | no |
| `capsule_nsh_front` | Listens for nsh/1, the remote shell, and serves one client at a time, in the server profile (`nonos-server`) alone; it holds no host secret | no |
| `capsule_nox_settle` | The settlement worker, in no desktop build | no |
| `capsule_prove_fetch` | Fetches for the app store and market index, in no desktop build | no |
| `capsule_spawn_proof` | The std::process test: a UDP socket's timeouts, and TCP streams from a peer QEMU's host runs at `10.0.2.2`, which it skips when no peer answers. Only a development seal enrolls it | no |
| `capsule_go_tests` | Runs the Go standard library's tests, its net packages' among them. Only a development seal enrolls it | no |
| `capsule_go_proof` | The Go port's bring-up proof: its socket and lookup checks talk to an echo server QEMU's host runs. Only a development seal enrolls it | no |
| `capsule_recon_probe` | Sends one HTTP GET to each address a signed scope file allows, for authorised testing; built only with `nonos-capsule-recon-probe`, which no standard image turns on | no |
| `capsule_tokio_smoke` | A runtime test for one test build | no |

The kernel's own copy of each grant is in `src/userspace/<capsule>/spawn.rs`,
and `scripts/cap_audit.py --strict` holds it to `Capsule.mk`.

Only `capsule_linux`'s install role holds Network, for the mirror a package
comes from (`src/userspace/capsule_linux/roles.rs`). Every Linux run starts
without it. A run whose program's policy names the Tor network
(`NET_ANON`), or whose Terminal box names destinations, reaches out only
through net.anon and net.socks5, the only network services the kernel lets a
ForeignExec holder without Network reach (`src/services/registry/policy.rs`),
and each serves the run only once it has granted it on what the kernel
reports (`userland/capsule_linux/design/network-grant.md`). So it goes over
Nym or Tor, never Direct.
