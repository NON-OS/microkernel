# zerostate_proofs

Host proofs for zero-state, the rule that a NONOS boot keeps nothing unless the policy capsule turns keeping on. The kernel keep and volume rules, the policy store latch, the leaf release of a dying address space and the hostname clear are mounted from their source, so what is proved is what the kernel runs ([`lib.rs`](src/lib.rs#L17 "mounted")). The privacy pages state the guarantee these rules carry ([privacy-guarantees](../../docs/security/privacy-guarantees.md)). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `src/memory/paging/manager/address_space` (1 file) | [`lib.rs:35`](src/lib.rs#L35 "leaf_release") |
| `src/security/zerostate` (2 files) | [`lib.rs:22`](src/lib.rs#L22 "keep_rule"), [`lib.rs:30`](src/lib.rs#L30 "volume_rule") |
| `src/sys/policy/hostname` (1 file) | [`lib.rs:38`](src/lib.rs#L38 "names_clear") |
| `userland/capsule_policy` (1 file) | [`lib.rs:26`](src/lib.rs#L26 "keep_once") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "mounted") | Mounts the kernel and policy source and declares the tests |
| [`sweep.rs`](src/sweep.rs#L17 "generator") | A small seeded generator, so a failing sweep names its seed |

## What it proves

- [`arm_tests.rs`](src/arm_tests.rs#L17 "keeping") (5 tests): only the policy capsule the kernel spawned, by its own pid and while it runs, may turn keeping on, and only on
- [`keep_tests.rs`](src/keep_tests.rs#L17 "keeping"), [`rule_tests.rs`](src/rule_tests.rs#L17 "anything") (5 tests): keeping is off at boot, on once granted and never off again; before it is on, a store write may only erase
- [`once_tests.rs`](src/once_tests.rs#L17 "Persistent") (2 tests): the persistent setting of the policy service and the kernel keep latch give the same answer after every set
- [`cycle_tests.rs`](src/cycle_tests.rs#L17 "service") (3 tests): vfs never calls the policy service, so the policy keeper writing through vfs cannot deadlock
- [`volume_tests.rs`](src/volume_tests.rs#L17 "nothing"), [`volume_glue.rs`](src/volume_glue.rs#L17 "matters"), [`volume_switch_glue.rs`](src/volume_switch_glue.rs#L17 "installed") (8 tests): on a boot that keeps nothing the data volume is in RAM, never on disk; the kernel asks the rule before keying a volume and before a sector reaches the disk; at arming the RAM volume is dropped, not copied
- [`leaf_tests.rs`](src/leaf_tests.rs#L17 "address"), [`scrub_tests.rs`](src/scrub_tests.rs#L17 "scrubbed") (7 tests): a leaf frame held alone is scrubbed before it is freed, a shared one or a device window is not freed there; the power-off scrub writes every leaf in place but never a device window
- [`names_tests.rs`](src/names_tests.rs#L17 "whatever") (2 tests): the wipe clears every byte and the length of the names

## Run it

```sh
cargo test --manifest-path userland/zerostate_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 32 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- `cycle_tests` and the volume glue read source text for the order of calls; they do not run vfs or the block layer.
- Scrubbing is checked on the rule and walk; no test reads physical memory after a real power-off.
- Firmware, device and network state outside the kernel are out of scope; the privacy pages list what zero-state does not cover.
