# nym_reply_proofs tls_shim

A host stand-in for the names the gateway wire of `net.nym` takes from `nonos_tls`: the `Io` trait, its error, the RTC clock and a stream session ([`Cargo.toml:3`](Cargo.toml#L3 "gateway wire")). [`nym_reply_proofs`](../README.md) takes it under the name `nonos_tls` ([`../Cargo.toml:24`](../Cargo.toml#L24 "tls_shim")).

The session seals nothing. It writes the hello as a handshake record and every body as an application record, each with its type byte first ([`src/lib.rs:47`](src/lib.rs#L47 "APPLICATION")), so a test can tell what went through a session from what was written to the socket directly. The peer refuses the handshake while `REFUSE` is set ([`src/lib.rs:39`](src/lib.rs#L39 "REFUSE")).

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `SessionError`, `Io`, `rtc_now`, `stream::connect`, `stream::Stream` |

## Limits

Nothing here checks a certificate or a record: the chain and the sealing are the real `nonos_tls`, which the wire calls unchanged ([`userland/capsule_net_nym/src/gateway_client/wire.rs:67`](../../capsule_net_nym/src/gateway_client/wire.rs#L67 "open")). These proofs hold only where the wire sends bytes, not what TLS does with them.

## Check it yourself

```
cargo test --manifest-path userland/nym_reply_proofs/Cargo.toml gateway_wire
```
