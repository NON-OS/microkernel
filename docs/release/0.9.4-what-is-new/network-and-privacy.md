# Network and privacy

The network stack is a set of capsules: net.core for frames, net.tcp and net.udp, net.sockets for programs, net.dns, and the two private routes, net.anon (Tor) and net.nym (the Nym mixnet). 0.9.4 reads the network choice of the person in one crate and maps it once, lets an app leave through the network its grant names, keeps clear DNS to the Direct route, and adds a sent ledger, a common User-Agent and a tool that measures each privacy row. nsh gains padded session frames, a signed client policy dialled with no name lookup, and checks of TPM and confidential VM evidence. The [NOX and the Agora](nox-and-the-agora.md) and [nodes and wallets](nodes-and-wallets.md) pages cover what rides on these routes.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    store[policy store]:::trusted
    choice[route_choice]:::ring3
    app[program]:::ring3
    sockets[net.sockets]:::ring3
    dns[net.dns]:::ring3
    anon[net.anon Tor]:::ring3
    nym[net.nym]:::ring3
    core[net.core and the sent ledger]:::ring3
    settings[Settings]:::ring3
    refused[E_NOT_DIRECT]:::refused
    store -->|stored route byte, read only here| choice
    choice -->|mapped choice per app| sockets
    choice -->|Direct or not| dns
    app -->|connect, connect by name| sockets
    sockets -->|stream off Direct| anon
    sockets -->|stream off Direct| nym
    dns -->|a lookup off Direct| refused
    anon -->|cells to relays| core
    nym -->|Sphinx packets to the gateway| core
    core -->|OP_LIST_SENT page| settings
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Route picking

- `route_choice` is the one reader of the stored network choice; an unknown byte, or a store that does not answer, maps to the Nym mixnet, never to Direct. Direct exists only in development and lab builds with the `direct-route` feature; in a release build the stored Direct byte is Nym. [`userland/route_choice/src/choice.rs:56`](../../../userland/route_choice/src/choice.rs#L56 "choice")
- An app whose grant names Nym or Tor leaves through that network, over the default of the person (O-N3). [`userland/route_choice/src/app.rs:28`](../../../userland/route_choice/src/app.rs#L28 "choice_for"), [`userland/capsule_net_sockets/src/server/handlers/app_route.rs:26`](../../../userland/capsule_net_sockets/src/server/handlers/app_route.rs#L26 "chosen_for")
- `nonos-ci/check-route-choice.py` fails on any Rust file outside the allowed places that names the stored policy field. [`nonos-ci/check-route-choice.py:71`](../../../nonos-ci/check-route-choice.py#L71 "readers")

### The stack

- net.dns sends a lookup upstream only on Direct; under Nym or Tor it refuses with E_NOT_DIRECT before the cache or the network is touched, and a program reaches a host by name through net.anon or net.nym, which resolve it at the exit. [`userland/capsule_net_dns/src/server/lookup_route.rs:29`](../../../userland/capsule_net_dns/src/server/lookup_route.rs#L29 "lookup_route")
- The sent ledger counts every frame net.core hands to a NIC by destination, in memory only, and OP_LIST_SENT pages it to the Settings app alone. [`userland/capsule_net_core/src/sent.rs:29`](../../../userland/capsule_net_core/src/sent.rs#L29 "note"), [`userland/capsule_net_core/src/server/handlers/ip/list_sent.rs:32`](../../../userland/capsule_net_core/src/server/handlers/ip/list_sent.rs#L32 "handle")
- net.core pushes TCP and UDP readiness to whoever watches a connection, listener or port, and net.sockets fans it out to waiting threads. [`userland/capsule_net_core/src/watch/engine.rs:42`](../../../userland/capsule_net_core/src/watch/engine.rs#L42 "watch")
- Loopback sockets at 127.0.0.0/8 are carried inside net.sockets and never become a frame; a non-blocking connect by name is added. [`userland/capsule_net_sockets/src/loopback/rules.rs:30`](../../../userland/capsule_net_sockets/src/loopback/rules.rs#L30 "dgram_fits"), [`userland/capsule_net_sockets/src/protocol/ops.rs:56`](../../../userland/capsule_net_sockets/src/protocol/ops.rs#L56 "OP_CONNECT_HOST_NB")
- net.tcp negotiates window scaling. [`userland/capsule_net_tcp/src/tcp/tcb.rs:58`](../../../userland/capsule_net_tcp/src/tcp/tcb.rs#L58 "agree_scale")
- `nonos_tls` can run its crypto in the caller, with the same crates and answers as the crypto pool, for a capsule that must not reach the pool. [`userland/nonos_tls/src/crypto_inproc.rs:73`](../../../userland/nonos_tls/src/crypto_inproc.rs#L73 "p256")

### Tor and Nym

- net.anon keys each stream by the process that sent it, and a circuit keeps the key of its first stream, so two apps never share an exit circuit. [`userland/capsule_net_anon/src/circuit/isolation.rs:58`](../../../userland/capsule_net_anon/src/circuit/isolation.rs#L58 "may_ride"), [`userland/capsule_net_anon/src/server/isolation_tag.rs:31`](../../../userland/capsule_net_anon/src/server/isolation_tag.rs#L31 "key")
- The link handshake after VERSIONS has one deadline and a cap of cells it reads past, and onion-service introduction tries one point at a time. [`userland/capsule_net_anon/src/link/budget.rs:24`](../../../userland/capsule_net_anon/src/link/budget.rs#L24 "MAX_IGNORED"), [`userland/capsule_net_anon/src/manager/onion/introduce.rs:31`](../../../userland/capsule_net_anon/src/manager/onion/introduce.rs#L31 "introduce")
- A guest family of the Linux personality reaches Tor only on a grant `linux_net_grant` decides from the facts the kernel reports, bound to that family, and a stream opens only to where the grant reaches. [`userland/linux_net_grant/src/decide.rs:31`](../../../userland/linux_net_grant/src/decide.rs#L31 "decide"), [`userland/linux_net_grant/src/table.rs:82`](../../../userland/linux_net_grant/src/table.rs#L82 "may_reach")
- net.nym takes mail sealed to its own address into one inbox session, delivers each reply to the session that asked, and admits from a fetched directory only public unicast addresses with valid ports. [`userland/capsule_net_nym/src/state/inbox.rs:45`](../../../userland/capsule_net_nym/src/state/inbox.rs#L45 "claim"), [`userland/capsule_net_nym/src/directory_sync/api/node_admit.rs:29`](../../../userland/capsule_net_nym/src/directory_sync/api/node_admit.rs#L29 "public_unicast")
- Every tool sends one common User-Agent, the one curl 8.11.1 sends, and `nonos-ci/user_agents.py` fails on a header that names NONOS. The TLS ClientHello still identifies NONOS. [`userland/nonos_user_agent/src/lib.rs:34`](../../../userland/nonos_user_agent/src/lib.rs#L34 "TOOL")

### nsh

- Session frames are padded to one of three bucket sizes; a keystroke, its echo and a KEEPALIVE all take the smallest, so frame length does not show what was typed. [`userland/nsh_wire/src/pad.rs:30`](../../../userland/nsh_wire/src/pad.rs#L30 "BUCKETS")
- The client dials a host from a signed `nsh-client-policy/1` file at the address it names, with no name lookup, and refuses a file older than the serial it kept. [`userland/nsh_client/src/connect/serial.rs:32`](../../../userland/nsh_client/src/connect/serial.rs#L32 "kept")
- `nsh_ek` checks the EK chain to pinned TPM vendor roots and makes the credential that proves the attestation key lives in that TPM; a juror of a NOX TPM challenge runs the same check. [`userland/nsh_ek/src/chain.rs:79`](../../../userland/nsh_ek/src/chain.rs#L79 "check_ek"), [`userland/nsh_ek/src/make.rs:74`](../../../userland/nsh_ek/src/make.rs#L74 "make_credential")
- `nsh_cvm` checks an AMD SEV-SNP report or an Intel TDX quote against the pinned vendor root, its revocation lists and the signed TCB levels. [`userland/nsh_cvm/src/snp/chain.rs:45`](../../../userland/nsh_cvm/src/snp/chain.rs#L45 "endorse"), [`userland/nsh_cvm/src/tdx/tcb/open.rs:86`](../../../userland/nsh_cvm/src/tdx/tcb/open.rs#L86 "open")

### Measuring privacy

- `tools/nonos-privacy` has one subcommand per row, PV1 to PV7: a host capture of an idle boot in each mode and of traffic to pinned relays, a scan for identifying data, a disk read for data at rest, the refusal log, an amnesic disk diff and the claims. Each prints PASS or FAIL and writes the evidence the release table quotes. [`tools/nonos_privacy/capture.py:83`](../../../tools/nonos_privacy/capture.py#L83 "add"), [`tools/nonos_privacy/__main__.py:26`](../../../tools/nonos_privacy/__main__.py#L26 "main")

## Changed

- net.anon names the Tor network it runs on: its sources, SOCKS front and the wallet and std network code move from the Anyone naming to Tor. [`userland/capsule_net_anon/src/main.rs:17`](../../../userland/capsule_net_anon/src/main.rs#L17 "Tor")
- Route links pick from the mapped choice and never read the stored byte, and net.core resets a direct connection once the choice leaves Direct. [`userland/nonos_route_link/src/pick.rs:115`](../../../userland/nonos_route_link/src/pick.rs#L115 "pick")

## Status and limits

From [privacy.md](../0.9.4/privacy.md), [os.md](../0.9.4/os.md) and [0.9.4-gates.md](../0.9.4-gates.md):

| Row | Status |
|---|---|
| PV1, over 24 hours idle in each mode, only what that mode needs | open |
| PV2, every connection through Tor or Nym | open |
| PV3, nothing identifying in what leaves | open: the published tree fails, 184 findings |
| PV4 to PV8 | open |
| PV9 and O-N12, every outgoing request in one page | open |
| PV10, no account of any kind | open |
| O-N1, conformance suites | open |
| O-N2, Tor and Nym the only routes out | open |
| O-N3, Tor or Nym chosen per app in its grant | open |
| O-N4, DNS only inside the tunnel | open |
| O-N5 to O-N11 | open |
| O-N8 and NET-CMP, the clients against Arti, C Tor and Nym | open |
| DC-6, city to city over Nym | open |
| D4, the Agora between two machines over Nym | open |

Not yet working: no row above has its capture or measurement from a booted image; the tool exists, the evidence does not. The TLS ClientHello still names NONOS.

## Check it yourself

```sh
python3 tools/nonos-privacy pv1 --image <image> --out <dir> --dry-run
python3 nonos-ci/check-route-choice.py
python3 nonos-ci/user_agents.py
cargo test --manifest-path userland/route_link_proofs/Cargo.toml
cargo test --manifest-path userland/dns_proofs/Cargo.toml
cargo test --manifest-path userland/net_core_proofs/Cargo.toml
cargo test --manifest-path userland/net_anon_proofs/Cargo.toml
cargo test --manifest-path userland/nym_inbox_proofs/Cargo.toml
cargo test --manifest-path userland/nsh_ek_proofs/Cargo.toml
cargo test --manifest-path userland/nsh_cvm_proofs/Cargo.toml
make check-nsh-release-refused
```
