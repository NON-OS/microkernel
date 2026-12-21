# usb_mic_proofs fuzz

A cargo-fuzz target for the packets a USB microphone sends its driver, through the capture ring
that [usb_mic_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "usb_mic_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`mic_ring`](fuzz_targets/mic_ring.rs#L28 "fuzz_target!(") | Nothing panics; for any run of packets [`put_packet`](../../capsule_driver_usb_mic/src/ring.rs#L62 "pub fn put_packet") takes and reads a client makes, at any frame size and packet share, every read is whole frames ([`mic_ring.rs:41`](fuzz_targets/mic_ring.rs#L41 "a read is whole frames")), the ring never holds more than its cap, and every byte that came is read, still held or counted as lost ([`mic_ring.rs:49`](fuzz_targets/mic_ring.rs#L49 "counted lost")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The descriptor walk, the class requests and the isochronous ring of the host are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/usb_mic_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run mic_ring -- -max_total_time=1800
```
