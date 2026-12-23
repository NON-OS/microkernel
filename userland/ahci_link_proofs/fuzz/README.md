# ahci_link_proofs fuzz

cargo-fuzz targets for what the AHCI driver takes from the IDENTIFY DEVICE block of a drive: the
capacity it serves and the model number and serial it shows, read by the identity files
[ahci_link_proofs](../README.md) mounts from the driver
([`Cargo.toml:31`](Cargo.toml#L31 "ahci_link_proofs"), [`lib.rs:21`](../src/lib.rs#L21 "identity"));
and for the body of a read or write a client sends, read by the parser the target mounts itself
([`ahci_rw.rs:38`](fuzz_targets/ahci_rw.rs#L38 "rw_parse.rs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ahci_identify`](fuzz_targets/ahci_identify.rs#L71 "assert_eq") | Any bytes as an IDENTIFY block: the capacity is exactly what a model of the rule gives, the 48-bit Address feature set supported and enabled under its validity bits, a 512-byte logical sector, and at least one and fewer than 2^48 sectors, with the refusal the rule names otherwise; the model number and serial are printable ASCII no longer than their fields. | nightly ([list](../../../fuzz/targets.json)) |
| [`ahci_rw`](fuzz_targets/ahci_rw.rs#L56 "assert_eq") | Any bytes as a read or write body and any disk size: a body shorter than its header is the size error; no sectors, more than one command moves, or a span that wraps is the argument error; a span past the disk is the range error; only then are the LBA and count those at their offsets. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/ahci_link_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run ahci_identify
cargo +nightly-2026-01-16 fuzz run ahci_rw
```

CI names each target in `fuzz/targets.json` as crate `userland/ahci_link_proofs` plus its target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from the list. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs them through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus: the input fills the ten words the rule reads before the
rest of the block, so libFuzzer reaches each branch of
[`capacity`](../../capsule_driver_ahci/src/identity/capacity.rs#L47 "pub fn capacity") from its
first inputs, and `.gitignore` keeps the corpus out of the tree.

## Limits

- `ahci_identify` run for 300 s on 2026-12-21, about 39 million inputs, no failure. With the validity bits of
  word 87 left unread as a planted fault, the run failed within 150 s.
- `ahci_rw` run for 300 s on 2026-12-23, about 110 million inputs, no failure. Two planted faults,
  a span one sector past the disk and a count one past the most a command moves let through, each
  failed within 1 s.
- The command path on the model HBA is not fuzzed here; the tests of the proof crate cover it.
