# capsule_prove_fetch

`capsule_prove_fetch` is `nonos.prove.fetch` [`userland/capsule_prove_fetch/Capsule.mk:17`](Capsule.mk#L17 "CAPSULE_HANDLE"). It carries kind-1 proof containers between `app.store` or `market.index` and the proof relay, and a sealed hardware receipt the person approved on the console, over Nym or Tor and never directly. It never holds `DeviceSecret` and never sees a witness [`userland/capsule_prove_fetch/src/main.rs:17-20`](src/main.rs#L17-L20 "//! nonos.prove.fetch: carries kind-1"): what it moves is a finished container, checked by its anchor on the way out and on the way back. It is `no_std` [`userland/capsule_prove_fetch/src/main.rs:22`](src/main.rs#L22 "no_std"). The full GUI image carries it [`Cargo.toml:1274-1277`](../../Cargo.toml#L1274-L1277 "microkernel-full-gui = ").

## Role

```text
 app.store ──PUT/GET/STATUS──┐
 market.index ──GET/STATUS───┘  port 5202, one frame, one answer
                             v
                    nonos.prove.fetch ── the desk (src/desk/, pure)
                             │
              nonos_route_link: the route the person chose
                    (Nym or Tor; Direct is refused)
                             │ TLS, the chain checked (nonos_tls)
                             v
         the pinned relay: PUT or GET /v1/proof/<anchor hex>,
                           PUT /v1/receipt/<digest hex>
```

## The desk

| Rule | Behaviour | Source |
|---|---|---|
| Who may ask | The caller is the pid that owns `app.store` or `market.index` in the kernel service registry. PUT is `app.store` alone; GET and STATUS are either. Anyone else is `EPERM` before its body is read; an unknown op is `EINVAL`. | [`userland/capsule_prove_fetch/src/callers.rs:30-34`](src/callers.rs#L30-L34 "pub fn caller"), [`userland/capsule_prove_fetch/src/desk/answer.rs:43-51`](src/desk/answer.rs#L43-L51 "let allowed = match h.op") |
| One transfer at a time | From its first PUT chunk or first GET to Held or Failed; one under way makes every other `EBUSY`. | [`userland/capsule_prove_fetch/src/desk/transfer.rs:17-19`](src/desk/transfer.rs#L17-L19 "//! What fetch holds") |
| A quiet PUT | A PUT whose bytes stop for 60,000 ms is dropped, whoever else asks meanwhile. | [`userland/capsule_prove_fetch/src/serve.rs:31`](src/serve.rs#L31 "const QUIET_MS"), [`userland/capsule_prove_fetch/src/serve.rs:47`](src/serve.rs#L47 "desk.abandon()") |
| Uploads | Chunks come in order, from one caller, for one listing and total; the last makes the anchor, or `NOT_CONTAINER` and nothing is sent. | [`userland/capsule_prove_fetch/src/desk/put.rs:53-63`](src/desk/put.rs#L53-L63 "let ours = ") |
| Downloads | Kept only when the bytes are a container whose anchor, under the listing asked for, is the anchor asked for; else `ANCHOR` and nothing is kept. A held container is answered from memory, 64 KiB at a time. | [`userland/capsule_prove_fetch/src/desk/finish.rs:35`](src/desk/finish.rs#L35 "anchor_of(&t.listing_id, b)"), [`userland/capsule_prove_fetch/src/desk/held.rs:50`](src/desk/held.rs#L50 "rest.len().min(GET_MAX)"), [`userland/nonos_proof_abi/src/wire/prove.rs:33`](../nonos_proof_abi/src/wire/prove.rs#L33 "pub const GET_MAX") |
| Receipts | RECEIPT (op 4) chunks come in order from one caller; the last is kept only when the bytes are a sealed `hwreport_seal` receipt, else `NOT_RECEIPT`; it is named by its send digest and never served to a GET. Its bytes are let go once carried. | [`userland/capsule_prove_fetch/src/desk/receipt.rs:66-70`](src/desk/receipt.rs#L66-L70 "if read(&t.bytes).is_err()"), [`userland/capsule_prove_fetch/src/desk/held.rs:31`](src/desk/held.rs#L31 "(!t.receipt"), [`userland/capsule_prove_fetch/src/desk/finish.rs:44`](src/desk/finish.rs#L44 "if t.receipt") |
| Approval | Before a receipt goes, and only once the relay and the route are known good, fetch takes the approval of the person for that digest from the kernel (`MkSendConsentTake`); without it the transfer fails `NOT_APPROVED` and nothing is sent. | [`userland/capsule_prove_fetch/src/carry.rs:57`](src/carry.rs#L57 "if receipt && mk_send_consent_take(anchor)") |

## The relay

The relay is a content-addressed store keyed by anchor and trusted for nothing; fetch speaks HTTP/1.1 over TLS, one request a connection, `Connection: close` [`userland/capsule_prove_fetch/src/desk/http.rs:17-20`](src/desk/http.rs#L17-L20 "//! What fetch says to the relay"), with the certificate chain checked: a certificate error ends the op as `RELAY` [`userland/capsule_prove_fetch/src/exchange.rs:40`](src/exchange.rs#L40 "SessionError::Certificate => Some(RELAY)"). The head of an answer is at most 8 KiB [`userland/capsule_prove_fetch/src/desk/reply.rs:24`](src/desk/reply.rs#L24 "pub const HEAD_MAX"). A 200 to a GET carries one `Content-Length` of at most 1 MiB; a `Transfer-Encoding`, a second length or a body longer than its length is refused [`userland/capsule_prove_fetch/src/desk/head.rs:32-38`](src/desk/head.rs#L32-L38 "transfer-encoding"), [`userland/nonos_proof_abi/src/container/parse.rs:27`](../nonos_proof_abi/src/container/parse.rs#L27 "pub const MAX_BYTES"). An upload is held at 200 or 201, a download at 200, a 404 is `ENOENT`, a 5xx is worth another connection and anything else is `RELAY` [`userland/capsule_prove_fetch/src/desk/verdict.rs:30-34`](src/desk/verdict.rs#L30-L34 "(true, 200 | 201)").

The route is the one the person chose: Nym or Tor; Direct, or no route, ends the op as `ROUTE` [`userland/capsule_prove_fetch/src/carry.rs:52-55`](src/carry.rs#L52-L55 "let read_ms = match route"). That holds in a development build too, where `direct-route` is compiled into `nonos_route_link` [`userland/capsule_prove_fetch/Capsule.mk:33`](Capsule.mk#L33 "CAPSULE_DEV_CARGO_FEATURES").

No relay is pinned yet: `RELAY` is `None` [`userland/capsule_prove_fetch/src/desk/relay.rs:23`](src/desk/relay.rs#L23 "pub const RELAY: Option"), so every transfer ends Failed with `NO_RELAY` before any connection is opened [`userland/capsule_prove_fetch/src/carry.rs:50`](src/carry.rs#L50 "PINNED.ok_or(NO_RELAY)"), and nothing leaves the machine.

| Budget | Value | Source |
|---|---|---|
| A stream opens within | 45,000 ms | [`userland/nonos_route_link/src/bounds.rs:51`](../nonos_route_link/src/bounds.rs#L51 "pub const OPEN_MS") |
| A read waits, Nym / Tor | 60,000 ms / 30,000 ms | [`userland/capsule_prove_fetch/src/desk/relay.rs:25-26`](src/desk/relay.rs#L25-L26 "pub const READ_NYM_MS") |
| One op | at most 180,000 ms over at most 6 connections | [`userland/capsule_prove_fetch/src/desk/relay.rs:27-28`](src/desk/relay.rs#L27-L28 "pub const OP_MS") |
| A read slice | 500 ms before the endpoint is answered again | [`userland/capsule_prove_fetch/src/io.rs:28`](src/io.rs#L28 "const SLICE_MS") |

Frames that come in during a transfer are answered between reads and writes, so STATUS is answered while a transfer runs [`userland/capsule_prove_fetch/src/io.rs:17-19`](src/io.rs#L17-L19 "//! The stream on the chosen route").

## IPC contract

The endpoint is `service:5202:nonos.prove.fetch` [`userland/capsule_prove_fetch/Capsule.mk:23`](Capsule.mk#L23 "CAPSULE_SERVICE_ENDPOINT"). Requests arrive with `MkIpcRecvFrom`, which names the sending pid, and each is answered with `MkIpcReply` [`userland/capsule_prove_fetch/src/serve.rs:63-70`](src/serve.rs#L63-L70 "ipc_recv_from(PORT"). The frame is `nonos_proof_abi::wire::fetch` with `FETCH_MAGIC`: PUT (1), GET (2), STATUS (3) and RECEIPT (4) [`userland/nonos_proof_abi/src/wire/fetch/ops.rs:35-38`](../nonos_proof_abi/src/wire/fetch/ops.rs#L35-L38 "pub const FETCH_MAGIC"), [`userland/nonos_proof_abi/src/wire/fetch/receipt.rs:30`](../nonos_proof_abi/src/wire/fetch/receipt.rs#L30 "pub const RECEIPT"), each answered with the transfer stage or a negative errno [`userland/capsule_prove_fetch/src/desk/errno.rs:19-22`](src/desk/errno.rs#L19-L22 "pub const EPERM") or fetch status, `NO_RELAY` (-1201) to `NOT_RECEIPT` (-1208) [`userland/nonos_proof_abi/src/wire/fetch/status.rs:20-35`](../nonos_proof_abi/src/wire/fetch/status.rs#L20-L35 "pub const NO_RELAY").

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x3D`: CoreExec, Network (the route to the relay), IPC (its endpoint, and `net.socks5` or `net.anon`), Memory (a container in flight, at most 1 MiB) and Crypto (`CryptoRandom` for TLS) [`userland/capsule_prove_fetch/Capsule.mk:8-26`](Capsule.mk#L8-L26 "0x01   CoreExec"). The same mask is declared in the `.nonos.caps` section of the binary [`userland/capsule_prove_fetch/src/caps.rs:26`](src/caps.rs#L26 "pub static NONOS_DECLARED_CAPS"). Debug is optional and granted only by a `capsule-serial-debug` build [`userland/capsule_prove_fetch/Capsule.mk:28`](Capsule.mk#L28 "CAPSULE_OPTIONAL_CAPS"). No `DeviceSecret` and no `FileSystem`. The kernel mirror is `src/userspace/capsule_prove_fetch` [`userland/capsule_prove_fetch/Capsule.mk:29`](Capsule.mk#L29 "CAPSULE_KERNEL_MIRROR").

## Files

| File | Holds |
|---|---|
| `src/main.rs` | the entry: the heap, then the endpoint |
| `src/serve.rs` | the receive loop and the quiet-PUT rule |
| `src/callers.rs` | the caller by its registered service |
| `src/carry.rs`, `src/exchange.rs`, `src/io.rs` | one transfer over the chosen route, one TLS connection, the stream as TLS reads it |
| `src/desk/` | the pure half |

## Testing

The capsule prints nothing on its own; a caller reads its state with STATUS. The pure half, `src/desk/`, runs on the host as it ships in `userland/proof_abi_proofs`, mounted by `#[path]` [`userland/proof_abi_proofs/src/lib.rs:23`](../proof_abi_proofs/src/lib.rs#L23 "capsule_prove_fetch/src/desk/mod.rs"); that crate runs in the flake check `proofs-proof_abi_proofs` like every proof crate [`tools/nix/checks.nix:22-24`](../../tools/nix/checks.nix#L22-L24 "proofDirs ="). The system-call half (`serve.rs`, `carry.rs`, `exchange.rs`, `io.rs`) has no host test. A booted run: Not tested in this release.
