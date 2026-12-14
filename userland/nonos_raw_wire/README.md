# nonos_raw_wire

`nonos_raw_wire` is the request and reply wire of `net.raw`, NRAW version 1, in one crate so `net.raw` and every client read and write the same bytes ([`lib.rs:17`](src/lib.rs#L17 "NRAW")). Its users are `capsule_net_raw`, `capsule_lab_probe`, `capsule_attack` and `net_raw_proofs` (their `Cargo.toml`). A request is a 16-byte header (magic, version, op, request id, body length) and a body; a reply is the request header with its own body length, a status i32, then its body.

| Op | Request body | Reply body |
|---|---|---|
| 1 [`OP_OPEN`](src/lib.rs#L38 "OP_OPEN") | `want` u32: inject and/or capture | handle u32 |
| 2 [`OP_SEND`](src/lib.rs#L40 "OP_SEND") | handle u32, one whole IPv4 packet, at most [`MAX_PACKET`](src/lib.rs#L51 "MAX_PACKET") 1500 bytes | none |
| 3 [`OP_RECV`](src/lib.rs#L43 "OP_RECV") | handle u32 | frames missed u32, then the frame |
| 4 [`OP_CLOSE`](src/lib.rs#L45 "OP_CLOSE") | handle u32 | none |

Statuses run from [`E_OK`](src/status.rs#L18 "E_OK") 0 to `E_INDICATOR` -10; a refused send names its reason, from malformed to protocol ([`status.rs:42`](src/status.rs#L42 "REASON_MALFORMED")), matching the parts of the admission rule in [nonos_raw_packet](../nonos_raw_packet/README.md).

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs#L32 "MAGIC") | magic, version, ops, size limits |
| [`src/read.rs`](src/read.rs#L38 "parse") | request parse and reply `answer` checked against op and request id |
| [`src/write.rs`](src/write.rs#L22 "reply") | request and reply writers |
| [`src/status.rs`](src/status.rs#L20 "E_BAD") | statuses and refusal reasons |

## Run it

```
cargo test --manifest-path userland/nonos_raw_wire/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; the wire is exercised by `userland/net_raw_proofs` (not run here).

## Limits

- Framing only; who may open a socket and what may be sent are decided in `capsule_net_raw` and `nonos_raw_packet`.
