# virtio_blk_proofs fuzz

cargo-fuzz target for what a virtio-blk device writes into its used ring, read by the queue of
the driver that [virtio_blk_proofs](../README.md) mounts
([`lib.rs:52`](../src/lib.rs#L52 "queue/mod.rs")) against the device it models
([`Cargo.toml:25`](../Cargo.toml#L25 "fuzzing")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`virtio_blk_used`](fuzz_targets/virtio_blk_used.rs#L84 "served") | Any run of up to eight one-sector reads, writes and flushes, each answered with a used entry whose index step, descriptor, length and status the input picks, on the legacy or the modern transport: a request succeeds only when the index moved by one, the entry names the head descriptor, the length is one the transport allows and the status is OK; an index moved out of turn or a foreign descriptor stalls the queue, and a stalled queue serves nothing. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/virtio_blk_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run virtio_blk_used
```

CI names the target in `fuzz/targets.json` as crate `userland/virtio_blk_proofs` plus its target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs it through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script. The tree holds 15 named seeds in `corpus/virtio_blk_used/hostile-*`, one for each way
a device answers out of turn (an index moved by two, not at all or backward, a foreign descriptor,
a length short, long or zero, a failed status, all of them at once, a stall then more requests), and
two good runs. They reach 250 edges where an empty corpus reaches 52. What libFuzzer adds beside
them [`.gitignore`](.gitignore#L2 "corpus") keeps out of the tree.

## Limits

- Run for 300 s on 2026-12-23, about 2.6 million inputs, no failure; again for 300 s from the
  named seeds on 2026-12-25, 2,717,747 inputs, 272 edges, no failure. With the descriptor left out
  of the match of a used entry as a planted fault, it failed within seconds.
- One sector a request, and one used entry an answer. Several requests in flight, the interrupt
  line and recovery after a stall are covered by the tests of the proof crate.
