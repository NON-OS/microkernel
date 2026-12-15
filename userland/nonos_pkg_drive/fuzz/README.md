# nonos_pkg_drive fuzz

cargo-fuzz targets for the parsers of the package drive in [nonos_pkg_drive](../README.md): the
header, the entry table, the group and chunk checks, a models drive and the MkDriveProof walk
([`Cargo.toml:4`](Cargo.toml#L4 "package"), [`Cargo.toml:18`](Cargo.toml#L18 "testing")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`pkg_header`](fuzz_targets/pkg_header.rs#L49 "assert") | `Header::parse`: an accepted header has aligned regions in order and apart, the image ending with the data, and one group per 2048 chunks. | nightly ([list](../../../fuzz/targets.json#L619 "pkg_header")) |
| [`pkg_table`](fuzz_targets/pkg_table.rs#L50 "assert") | `Table::check`: an accepted table keeps every rule; each entry is found by its path and every file lies inside the data. | nightly ([list](../../../fuzz/targets.json#L623 "pkg_table")) |
| [`pkg_chunks`](fuzz_targets/pkg_chunks.rs#L72 "assert") | Over a real digest tree, a flipped byte in data, chunk digest or group list is refused at the level that holds it, and nowhere else. | nightly ([list](../../../fuzz/targets.json#L627 "pkg_chunks")) |
| [`pkg_models`](fuzz_targets/pkg_models.rs#L54 "assert") | A models drive of 1 to 4 pinned files: each pin finds its file whole from any offset; with one bit flipped, every read is refused or the bytes of the file. | nightly ([list](../../../fuzz/targets.json#L663 "pkg_models")) |
| [`pkg_proof`](fuzz_targets/pkg_proof.rs#L62 "assert") | The MkDriveProof walk ends in a digest or a refusal, never a panic, and never feeds a piece of the wrong length. | nightly ([list](../../../fuzz/targets.json#L631 "pkg_proof")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_pkg_drive/fuzz
cargo +nightly-2026-01-16 fuzz run pkg_header
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_pkg_drive` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nonos_pkg_drive-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

A corpus is committed: `corpus/pkg_models/` (120 files). `cargo fuzz run <target>` reads and grows
`corpus/<target>/`, so a run starts from these inputs; there is no seed script. This directory has
no `.gitignore`.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
