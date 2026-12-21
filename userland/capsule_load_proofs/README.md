# capsule_load_proofs

A host proof crate for the clock gate of the kernel capsule loader: the function that decides
whether the validity window of a capsule certificate is checked at all. It compiles the kernel
source of that gate by `#[path]` and checks it on the host
([`userland/capsule_load_proofs/Cargo.toml:4-6`](Cargo.toml#L4-L6 "certificate clock gate")).
It has no dependencies
([`userland/capsule_load_proofs/Cargo.toml:15`](Cargo.toml#L15 "dependencies")).

## What it compiles

| Mounted file | As | Source |
|---|---|---|
| `src/kernel_core/process_spawn/capsule_spawn/from_vfs/validity_clock.rs` | `validity_clock` | [`userland/capsule_load_proofs/src/lib.rs:5-6`](src/lib.rs#L5-L6 "validity_clock") |

`lib.rs` also exports a `validity_now_ms` wrapper over the mounted function
([`userland/capsule_load_proofs/src/lib.rs:8-12`](src/lib.rs#L8-L12 "validity_now_ms")); the
tests call the mounted function directly
([`userland/capsule_load_proofs/src/tests.rs:6`](src/tests.rs#L6 "crate::validity_clock::validity_now_ms")).

## The shipping code under test

`validity_now_ms(now)` returns `Some(now)` when `now` is at or above `MIN_PLAUSIBLE_UNIX_MS`,
1_577_836_800_000 ms (2020-01-01T00:00:00Z), and `None` below it
([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/validity_clock.rs:17-29`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/validity_clock.rs#L17-L29 "MIN_PLAUSIBLE_UNIX_MS")).
Before the wall clock is set from the RTC or firmware it counts uptime from 0, so a value under
the floor cannot be a real date. `None` skips the `valid_from`/`valid_until` check, and the
signature and trust anchor still decide the load
([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/validity_clock.rs:22-26`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/validity_clock.rs#L22-L26 "valid_until")).

The kernel calls it in two places, each with `crate::sys::unix_ms()`:

| Caller | Path | Source |
|---|---|---|
| runtime load of a capsule from the vfs | `trust_and_now` | [`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/trust.rs:25-36`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/trust.rs#L25-L36 "validity_now_ms") |
| the capsule verify system call | `verify` | [`src/syscall/microkernel/capsule_verify/verify.rs:58-60`](../../src/syscall/microkernel/capsule_verify/verify.rs#L58-L60 "validity_now_ms") |

The comment at the first caller records why the gate exists: comparing a wall-clock
`valid_from_ms` with uptime rejected every runtime-loaded capsule as `NotYetValid`
([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/trust.rs:27-33`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/trust.rs#L27-L33 "NotYetValid")).

## What the tests check

| Test | Inputs | Expected | Source |
|---|---|---|---|
| `uptime_before_the_clock_is_set_skips_the_window` | 0 ms, 5_000 ms (about 5 s), 60_000_000 ms (about 16 h) | `None` for each | [`userland/capsule_load_proofs/src/tests.rs:8-13`](src/tests.rs#L8-L13 "uptime_before_the_clock_is_set_skips_the_window") |
| `a_plausible_wall_clock_enforces_the_window` | the floor less 1 ms; the floor; 1_782_864_000_000 ms (2026-07-01) | `None`; then each value unchanged | [`userland/capsule_load_proofs/src/tests.rs:15-22`](src/tests.rs#L15-L22 "a_plausible_wall_clock_enforces_the_window") |

## Running

```sh
cd userland/capsule_load_proofs
cargo test --release
nix build .#checks.x86_64-linux.proofs-capsule_load_proofs -L
```

`.github/workflows/verify.yml` does not name this crate. It is still a Nix check: every
`*_proofs` directory under `userland` with a `Cargo.lock` is a lane, named `proofs-<dir>`
([`tools/nix/checks.nix:22-24`](../../tools/nix/checks.nix#L22-L24 "proofDirs"),
[`tools/nix/checks.nix:118`](../../tools/nix/checks.nix#L118 "laneName")). Its Nix inputs are
the crate and the one kernel file
([`tools/nix/inputs.json:4996-5001`](../../tools/nix/inputs.json#L4996-L5001 "validity_clock.rs")).

## Not covered

The tests check the threshold function only. Whether the callers then enforce the window
correctly, how `unix_ms()` is set from the RTC or firmware, and the signature and trust anchor
checks that still gate a load when the window is skipped are not exercised here.
