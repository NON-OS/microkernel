# capsule_wayland_proofs fuzz

cargo-fuzz target for the Wayland server of the Linux personality, mounted whole by
[capsule_wayland_proofs](../README.md) ([`Cargo.toml:17`](Cargo.toml#L17 "Wayland")). It links the
proof crate with its libc and app skeleton shims
([`Cargo.toml:35`](Cargo.toml#L35 "nonos_capsule_wayland_proofs"),
[`Cargo.toml:36`](Cargo.toml#L36 "capsule_wayland_proofs_libc_shim"),
[`Cargo.toml:37`](Cargo.toml#L37 "capsule_wayland_proofs_skeleton_shim")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`wayland_session`](fuzz_targets/wayland_session.rs#L142 "assert") | One client session: every global bound, then requests to objects held or never made, raw wire bytes, shm descriptors and desktop input. The server never panics, answers with whole events, and keeps surfaces, buffers and pools at most 4096 and restacks at most 256. | nightly ([list](../../../fuzz/targets.json#L315 "wayland_session")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/capsule_wayland_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run wayland_session
```

CI names each target in `fuzz/targets.json` as crate `userland/capsule_wayland_proofs` plus the
target name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-capsule_wayland_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`). Each input starts from a fresh desktop and
host world on a clock that moves 17 ms a step, so a run does not depend on the inputs before it
([`fuzz_targets/wayland_session.rs:17`](fuzz_targets/wayland_session.rs#L17 "Wayland")).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
