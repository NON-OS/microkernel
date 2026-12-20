# nonos_roughtime

Roughtime as RFC 10049 (October 2026) states it, for a client whose only way out is a TCP stream through Tor or Nym. It builds the request, frames it for TCP, checks a signed answer, and finds the clock offset enough servers agree on. It holds no transport and sets no clock: the caller carries the bytes and sets the time.

## How it works

The request carries VER, SRV, NONC, TYPE and ZZZZ, padded to 1024 bytes ([`src/request.rs:34`](src/request.rs#L34 "REQUEST_LEN")), so a server may answer with a long Merkle path. A packet is `ROUGHTIM`, a length and a message, and a message longer than 4096 bytes is refused ([`src/packet.rs:31`](src/packet.rs#L31 "MAX_MESSAGE")).

An answer is believed only once the delegation verifies under the pinned long-term key ([`src/verify.rs:94`](src/verify.rs#L94 "Delegation")), the signed response verifies under the delegated key, the radius is not zero, the time lies in the window of the delegation ([`src/verify.rs:112`](src/verify.rs#L112 "midp < mint")), and the Merkle path leads from this request to the signed root ([`src/merkle.rs:48`](src/merkle.rs#L48 "bits == 0")).

Each answer bounds the offset of the local clock to an interval: the server made its time between the send and the receipt, within its radius ([`src/quorum.rs:58`](src/quorum.rs#L58 "sample")). A time is taken only when three or more servers share an offset ([`src/quorum.rs:34`](src/quorum.rs#L34 "QUORUM")), and the shared interval is no wider than 10 000 ms ([`src/quorum.rs:40`](src/quorum.rs#L40 "MAX_SPREAD_MS")).

| File | Holds |
|---|---|
| [`src/message.rs`](src/message.rs) | the tag-value message reader |
| [`src/packet.rs`](src/packet.rs) | the TCP framing |
| [`src/request.rs`](src/request.rs) | the request |
| [`src/verify.rs`](src/verify.rs) | the checks of an answer |
| [`src/merkle.rs`](src/merkle.rs) | the Merkle path check |
| [`src/quorum.rs`](src/quorum.rs) | the offset servers agree on |
| [`src/tag.rs`](src/tag.rs) | the tags |

## Limits

Timestamps are whole seconds and a server without leap second data sets a radius of at least 3 s (RFC 10049 section 5.2.5), so one answer bounds the time to about 6 s plus the round trip. The quorum narrows that only as far as the servers overlap.

The crate does not choose servers or hold their keys. Which servers answer over TCP, and which versions they take, is not shown here.

## Check it yourself

```
cargo test --manifest-path userland/net_proofs/Cargo.toml roughtime
```
