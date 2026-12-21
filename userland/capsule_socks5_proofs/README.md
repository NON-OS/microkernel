# capsule_socks5_proofs

Host tests for `net.socks5`, the SOCKS5 proxy in `userland/capsule_socks5` that carries client streams over the Nym mixnet, served on port 4908 ([`userland/capsule_socks5/Capsule.mk:12`](../capsule_socks5/Capsule.mk#L12 "CAPSULE_SERVICE_ENDPOINT")). The crate mounts the pure modules of the capsule by `#[path]` and drives them with hand-built bytes [`userland/capsule_socks5_proofs/src/lib.rs:2-3`](src/lib.rs#L2-L3 "//! Host proofs for the SOCKS5 proxy")` and drives it]. The Cargo package is named `socks5_proofs`; it depends on `spin` and on `nonos_policy_proto` for the route constants [`userland/capsule_socks5_proofs/Cargo.toml:8`](Cargo.toml#L8 "name = "), [`userland/capsule_socks5_proofs/Cargo.toml:16-18`](Cargo.toml#L16-L18 "spin =").

## What it mounts

| Shipping source | Module | Holds |
|---|---|---|
| `capsule_socks5/src/wire/mod.rs` | `wire` [`userland/capsule_socks5_proofs/src/lib.rs:51`](src/lib.rs#L51 "capsule_socks5/src/wire/mod.rs") | the RFC 1928 greeting, request and reply codec |
| `capsule_socks5/src/conn/mod.rs` | `conn` [`userland/capsule_socks5_proofs/src/lib.rs:19`](src/lib.rs#L19 "capsule_socks5/src/conn/mod.rs") | the handshake state machine of one client |
| `capsule_socks5/src/server/request/mod.rs`, `reply.rs`, `inbox.rs`, `kept.rs`, `gather.rs`, `parked.rs`, `clients.rs`, `who.rs` | [`userland/capsule_socks5_proofs/src/lib.rs:17-39`](src/lib.rs#L17-L39 "server/clients.rs") | frame decode, reply markers, in-order delivery, the kept numbered answer, filling one answer, the parked state, the client table |
| `capsule_socks5/src/manager/mod.rs` | `manager` [`userland/capsule_socks5_proofs/src/lib.rs:27`](src/lib.rs#L27 "capsule_socks5/src/manager/mod.rs") | the connection id table |
| `capsule_socks5/src/tunnel/mod.rs` | `tunnel` [`userland/capsule_socks5_proofs/src/lib.rs:35`](src/lib.rs#L35 "capsule_socks5/src/tunnel/mod.rs") | Nym `Socks5Request` framing inside the provider envelope |
| `capsule_socks5/src/nym/batch.rs`, `choose.rs`, `watch.rs` | [`userland/capsule_socks5_proofs/src/lib.rs:13-15`](src/lib.rs#L13-L15 "nym/batch.rs"), [`userland/capsule_socks5_proofs/src/lib.rs:37`](src/lib.rs#L37 "nym/watch.rs") | batched answers of `net.nym`, exit choice, exit silence record |
| `nonos_route_link/src/frame.rs`, `answer.rs`, `pick.rs` | `route_frame`, `route_answer`, `route_pick` [`userland/capsule_socks5_proofs/src/lib.rs:42-49`](src/lib.rs#L42-L49 "nonos_route_link/src/answer.rs") | the terminal side of the conversation and the rule for which network it leaves by |
| `route_choice/src/choice.rs` | `route_choice` [`userland/capsule_socks5_proofs/src/lib.rs:8`](src/lib.rs#L8 "route_choice/src/choice.rs") | the stored network choice, mapped once |

`src/kept_harness.rs` drives `request` and `kept` the way the run loop of the server does ([`userland/capsule_socks5_proofs/src/kept_harness.rs:10`](src/kept_harness.rs#L10 "use crate::request")).

## Bounds held

| Bound | Value | Source |
|---|---|---|
| One answer | 32 KiB | [`userland/capsule_socks5/src/server/reply.rs:62`](../capsule_socks5/src/server/reply.rs#L62 "pub const ANSWER_MAX") |
| Held per stream / chunks per stream / held in all | 1 MiB / 1,024 / 6 MiB | [`userland/capsule_socks5/src/server/inbox.rs:24-31`](../capsule_socks5/src/server/inbox.rs#L24-L31 "pub const CONN_HELD_MAX") |
| Gap before it is reported | 60,000 ms | [`userland/capsule_socks5/src/server/inbox.rs:40`](../capsule_socks5/src/server/inbox.rs#L40 "pub const GAP_MS") |
| One batched message | 512 KiB | [`userland/capsule_socks5/src/nym/batch.rs:42`](../capsule_socks5/src/nym/batch.rs#L42 "pub const MESSAGE_MAX") |
| Exit silence, unproven / proven | 45,000 ms / 90,000 ms | [`userland/capsule_socks5/src/nym/watch.rs:49`](../capsule_socks5/src/nym/watch.rs#L49 "pub const SILENCE_MS"), [`userland/capsule_socks5/src/nym/watch.rs:61`](../capsule_socks5/src/nym/watch.rs#L61 "pub const PROVEN_SILENCE_MS") |
| Clients | 32 | [`userland/capsule_socks5/src/server/clients.rs:26`](../capsule_socks5/src/server/clients.rs#L26 "pub const MAX_CLIENTS") |

## What the tests hold

| Module | Properties |
|---|---|
| `wire_tests.rs` | no-auth detection; IPv4, IPv6 and domain CONNECT with network-order ports; a truncated request is incomplete, not an error; BIND, UDP and unknown address types refused; the ten-byte reply [`userland/capsule_socks5_proofs/src/wire_tests.rs:14-102`](src/wire_tests.rs#L14-L102 "fn greeting_detects_no_auth") |
| `conn_tests.rs` | greeting, CONNECT then relay, a domain carried unresolved, a failed open replies its code and closes, unsupported commands, split and pipelined input [`userland/capsule_socks5_proofs/src/conn_tests.rs:19-114`](src/conn_tests.rs#L19-L114 "fn no_auth_greeting_is_accepted_and_advances") |
| `inbox_tests.rs` | early chunks wait for the gap, streams stay apart, duplicates dropped, a close reported with its bytes, per-stream and shared bounds with the heaviest stream ended, a gap past a resend reported [`userland/capsule_socks5_proofs/src/inbox_tests.rs:14-201`](src/inbox_tests.rs#L14-L201 "fn chunks_in_order_come_straight_back") |
| `gather_tests.rs` | a 100 KB flight of 64 messages of 1600 bytes, reordered, comes back whole in a handful of polls; an answer waits only with nothing to give; another stream cannot hold a poll back; arbitrary replies never overrun [`userland/capsule_socks5_proofs/src/gather_tests.rs:145-149`](src/gather_tests.rs#L145-L149 "/// A 100 KB server flight"), [`userland/capsule_socks5_proofs/src/gather_tests.rs:313`](src/gather_tests.rs#L313 "fn arbitrary_replies_never_panic_and_never_overrun") |
| `batch_tests.rs` | several messages per answer, one split across answers, unplaceable pieces and malformed answers dropped, arbitrary answers never panic [`userland/capsule_socks5_proofs/src/batch_tests.rs:32-114`](src/batch_tests.rs#L32-L114 "fn several_whole_messages_in_one_answer") |
| `reply_tests.rs` | an empty answer is still a one-byte message; markers distinct; unmarked and unknown markers refused [`userland/capsule_socks5_proofs/src/reply_tests.rs:10-91`](src/reply_tests.rs#L10-L91 "fn an_empty_answer_is_still_a_message") |
| `kept_tests.rs` | a lost numbered answer is given again and bytes are carried once; a joined answer stays within its bound [`userland/capsule_socks5_proofs/src/kept_tests.rs:20-101`](src/kept_tests.rs#L20-L101 "fn a_numbered_frame_parses") |
| `stream_tests.rs` | named streams of one caller are keyed on the attested pid and stay apart; one caller holds a bounded share [`userland/capsule_socks5_proofs/src/stream_tests.rs:26-101`](src/stream_tests.rs#L26-L101 "fn a_frame_naming_a_stream_parses") |
| `parked_tests.rs` | before `net.nym` is up the proxy says it waits and answers each frame the same way [`userland/capsule_socks5_proofs/src/parked_tests.rs:21-59`](src/parked_tests.rs#L21-L59 "fn a_parked_proxy_says_it_waits_for_net_nym") |
| `ended_tests.rs`, `refusal_tests.rs` | ended callers give their slots back; each exit refusal reads as its class [`userland/capsule_socks5_proofs/src/ended_tests.rs:17`](src/ended_tests.rs#L17 "fn ended_callers_give_their_slots_back"), [`userland/capsule_socks5_proofs/src/refusal_tests.rs:34-53`](src/refusal_tests.rs#L34-L53 "fn each_refusal_reads_as_its_class") |
| `manager_tests.rs` | nonzero, non-repeating ids; slot reuse; a full table refuses; per-connection send sequences [`userland/capsule_socks5_proofs/src/manager_tests.rs:7-93`](src/manager_tests.rs#L7-L93 "fn open_assigns_nonzero_id_and_maps_back") |
| `tunnel_tests.rs` | host:port rendering per address type inside the provider envelope, protocol 3 [`userland/capsule_socks5_proofs/src/tunnel_tests.rs:2-10`](src/tunnel_tests.rs#L2-L10 "//! Proofs for the Nym") |
| `watch_tests.rs`, `choose_tests.rs` | a silent exit rotates after its budget; one that delivered or was configured never does; the next exit skips silent ones and memory stays bounded [`userland/capsule_socks5_proofs/src/watch_tests.rs:105-129`](src/watch_tests.rs#L105-L129 "fn silence_past_the_budget_rotates"), [`userland/capsule_socks5_proofs/src/choose_tests.rs:24-84`](src/choose_tests.rs#L24-L84 "fn a_fresh_session_takes_the_place_it_is_at") |
| `terminal_tests.rs` | the frames of `nonos_route_link` read as numbered stream bytes; a lost answer is collected without carrying bytes twice [`userland/capsule_socks5_proofs/src/terminal_tests.rs:41-87`](src/terminal_tests.rs#L41-L87 "fn a_bare_greeting_is_not_a_request") |
| `terminal_route_tests.rs` | an unreadable policy store is the mixnet and never direct; Direct only when chosen and only with `direct-route`; Tor through `net.anon` [`userland/capsule_socks5_proofs/src/terminal_route_tests.rs:36-43`](src/terminal_route_tests.rs#L36-L43 "fn an_unreadable_store_is_the_mixnet_and_never_direct") |
| `request_fuzz_tests.rs` | 200,000 random frames and handshakes through `ask` and the handshake machine: no panic, `ask` names exactly its bytes, replies fit, at most one request held [`userland/capsule_socks5_proofs/src/request_fuzz_tests.rs:33`](src/request_fuzz_tests.rs#L33 "const FUZZ_ROUNDS"), [`userland/capsule_socks5_proofs/src/request_fuzz_tests.rs:17-24`](src/request_fuzz_tests.rs#L17-L24 "//! Any bytes a client can send") |

The cargo-fuzz target `socks5_request` runs the same two readers on any bytes [`userland/capsule_socks5_proofs/fuzz/fuzz_targets/socks5_request.rs:17-23`](fuzz/fuzz_targets/socks5_request.rs#L17-L23 "//! net.socks5's readers") and is listed under `ci` in [`fuzz/targets.json:455`](../../fuzz/targets.json#L455 "userland/capsule_socks5_proofs"); see [fuzz/README.md](fuzz/README.md).

## Run it

```sh
cd userland/capsule_socks5_proofs && cargo test --release
cargo test --release --features direct-route
nix build .#checks.x86_64-linux.proofs-capsule_socks5_proofs -L
nix build .#checks.x86_64-linux.proofs-capsule_socks5_proofs-direct-route -L
```

`nix flake check` runs two lanes. `proofs-capsule_socks5_proofs` is the release build: every `userland/*_proofs` crate with a `Cargo.lock` is a proof lane [`tools/nix/checks.nix:22-24`](../../tools/nix/checks.nix#L22-L24 "proofDirs ="). `proofs-capsule_socks5_proofs-direct-route` builds as a development image does, with Direct compiled in [`userland/capsule_socks5_proofs/Cargo.toml:27`](Cargo.toml#L27 "feature-lanes"), listed in [`tools/nix/test-lanes.json:37`](../../tools/nix/test-lanes.json#L37 "userland/capsule_socks5_proofs+direct-route"). Each lane runs `cargo test --release` with overflow checks on [`tools/nix/checks.nix:149`](../../tools/nix/checks.nix#L149 "cargo test --frozen --release --config"), then clippy with `-D warnings` over all targets [`tools/nix/checks.nix:110`](../../tools/nix/checks.nix#L110 "cargo clippy --frozen --release --all-targets").

## Not covered

The IPC calls to `net.nym`, session open, send and receive, exit discovery and bootstrap, `server/run.rs`, `server/relay.rs` and the setup wait make system calls and are not mounted. The loop `relay.rs` runs for each answer is `server/gather.rs`, which is.
