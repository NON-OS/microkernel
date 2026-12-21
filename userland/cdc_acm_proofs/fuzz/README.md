# cdc_acm_proofs fuzz

A cargo-fuzz target for what a client and a CDC-ACM device send the serial driver, through the
driver source that [cdc_acm_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "cdc_acm_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`acm_wire`](fuzz_targets/acm_wire.rs#L75 "fuzz_target!(") | Nothing panics; a request's body is exactly the length its header names, a reply reads back as the status and data it was framed with, a line state is taken only from a notice about this interface, and the receive queue keeps bytes in order up to its bound. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first input byte picks what the rest is:

- a client request: [`decode`](../../capsule_driver_cdc_acm/src/frame.rs#L26 "pub fn decode")
  gives a body of the length the header names
  ([`acm_wire.rs:36`](fuzz_targets/acm_wire.rs#L36 "the length the header names")), and the
  reply framed for it reads back with its status and data
  ([`acm_wire.rs:19`](fuzz_targets/acm_wire.rs#L19 "a reply reads back"));
- a device notice:
  [`serial_state`](../../capsule_driver_cdc_acm/src/acm/notice.rs#L33 "pub fn serial_state")
  takes one only for SERIAL_STATE about this interface, and its events are forgotten once read;
- a run of puts and takes on the receive queue, against a model: bytes come out in the order
  they came, and never more than the queue's bound is held
  ([`acm_wire.rs:68`](fuzz_targets/acm_wire.rs#L68 "in the order they came")).

## Limits

- The line coding and control requests the driver sends are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/cdc_acm_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run acm_wire -- -max_total_time=1800
```
