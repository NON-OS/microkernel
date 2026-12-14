# sent_ledger

The crate `nonos_sent_ledger`: every destination frames have left this machine for since boot, held in memory by the capsule that hands frames to the NIC, for the Settings app to show ([`lib.rs:17`](src/lib.rs#L17 "destination")). `capsule_net_core` keeps it on the desktop and `capsule_net_l2` on the split stack; `capsule_settings` reads the pages ([`Cargo.toml:5`](Cargo.toml#L5 "net.core")). It is `no_std`, with no allocation and no dependencies, and it is never written to disk: it ends with the boot ([`ledger.rs:19`](src/ledger.rs#L19 "never")).

## What it holds

| File | Role |
|---|---|
| [`flow.rs`](src/flow.rs#L58 "read") | one outgoing frame read from its bytes alone: who built it, protocol, IPv4 address and port |
| [`ledger.rs`](src/ledger.rs#L50 "note") | one entry per sender and destination with first and last send time, frames and bytes |
| [`wire.rs`](src/wire.rs#L35 "page") | the ledger a page at a time: a 12-byte head, then 40-byte little-endian records |

At most [`CAP`](src/ledger.rs#L26 "CAP") = 64 destinations are held. Past that the one sent to longest ago is dropped and `dropped` counts it, so the page says the list is not whole ([`ledger.rs:25`](src/ledger.rs#L25 "dropped")).

## Run it

```sh
cargo test --manifest-path userland/sent_ledger/Cargo.toml
```

Run on 2026-12-14: it builds and runs 0 tests; the crate has none. `l2_proofs` and `capsule_settings_proofs` depend on it and test it through their own suites.

## Limits

- IPv4 only: other Ethernet types are recorded by number, with no address.
- It records what left the NIC from this capsule, not traffic a driver sends on its own.
- Counters saturate rather than wrap.
