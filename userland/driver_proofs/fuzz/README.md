# driver_proofs fuzz

cargo-fuzz target for the IPC request decoders of the driver capsules and the vfs, each mounted by
its proof crate ([`Cargo.toml:17`](Cargo.toml#L17 "IPC")): driver_proofs, nvme_proofs,
virtio_blk_proofs, e1000_proofs, rtl8139_proofs, xhci_proofs, virtio_net_proofs and fs_proofs
([`Cargo.toml:32`](Cargo.toml#L32 "driver_proofs"), [`Cargo.toml:39`](Cargo.toml#L39 "fs_proofs")).
See [driver_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ipc_decoders`](fuzz_targets/ipc_decoders.rs#L26 "assert") | Any bytes as an IPC request: every decoder is total, and decodes the same bytes the same way twice. | nightly ([list](../../../fuzz/targets.json#L109 "ipc_decoders")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/driver_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run ipc_decoders
```

CI names each target in `fuzz/targets.json` as crate `userland/driver_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-driver_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
