# edid_proofs fuzz

cargo-fuzz target for the EDID readers of the display path of the kernel and of the loader, mounted
by [edid_proofs](../README.md) from nonos_edid and the loader `gop/pick.rs`
([`Cargo.toml:17`](Cargo.toml#L17 "EDID"), [`lib.rs:24`](../src/lib.rs#L24 "nonos_edid")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`edid`](fuzz_targets/edid.rs#L52 "assert") | Base block, CTA-861, DisplayID and the loader base block reader: none panics or reads past the bytes; what `parse` keeps is a whole number of blocks and a prefix of the input; every extension lies inside it with a good checksum; a text descriptor is at most 13 bytes; the loader picks the native mode the kernel picks. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/edid_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run edid
```

CI names each target in `fuzz/targets.json` as crate `userland/edid_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-edid_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`). The first input byte chooses whether the
header is written and each checksum sealed, so mutations reach the readers behind those gates
([`fuzz_targets/edid.rs:20`](fuzz_targets/edid.rs#L20 "checksum")).

## Limits

- Run for 300 s on 2026-12-23, about 6.9 million inputs, no failure. With an extension block
  handed out without its checksum tested as a planted fault, it failed within 3 s; a target checks
  only what its assertions name.
