# capsule_std_tests

The integration tests of the Rust standard library (`library/std/tests` in the rust-src component of the pinned toolchain, nightly-2026-01-16 [`rust-toolchain.toml:2`](../../rust-toolchain.toml#L2 "channel")), merged into one libtest program and run on a booted NONOS [`userland/capsule_std_tests/Capsule.mk:1`](Capsule.mk#L1 "std_tests: the upstream std integration tests"). They are Rust project code under MIT OR Apache-2.0, as the `license` of this crate says [`userland/capsule_std_tests/Cargo.toml:6`](Cargo.toml#L6 "license = "). The capsule is development-only [`userland/capsule_std_tests/Capsule.mk:33`](Capsule.mk#L33 "CAPSULE_DEV_ONLY").

## How `src/` is made

`tools/merge.py` produced `src/` from the upstream directory [`userland/capsule_std_tests/tools/merge.py:1`](tools/merge.py#L1 "Merge library/std/tests"): each test file becomes a module of one crate ([`userland/capsule_std_tests/src/main.rs:68-114`](src/main.rs#L68-L114 "mod ambiguous_hash_map")), the crate-level `#![feature]` and `cfg_attr` attributes move to the root, and `pipe_subprocess`, which has its own `main`, is left out [`userland/capsule_std_tests/tools/merge.py:13`](tools/merge.py#L13 "SKIP = "). The tests own dev-dependencies, `rand` and `rand_xorshift`, are ordinary dependencies, since a binary target sees no dev-dependencies [`userland/capsule_std_tests/Cargo.toml:19-20`](Cargo.toml#L19-L20 "rand = ").

Nothing in the tests is changed but the layout and two ports, which `merge.py` applies by file name (`PORTS`) [`userland/capsule_std_tests/tools/merge.py:48-52`](tools/merge.py#L48-L52 "PORTS = {"). Each teaches a test what to expect of NONOS or of the layout; neither changes what it checks:

| File | Port | Where it lands |
|---|---|---|
| `path.rs` | NONOS paths are `/`-separated as on wasi, so `test_push` and `test_set_file_name` list `target_vendor = "nonos"` beside wasi | [`userland/capsule_std_tests/src/path.rs:1681`](src/path.rs#L1681 "target_vendor = "), [`userland/capsule_std_tests/src/path.rs:1682`](src/path.rs#L1682 "target_vendor = ") |
| `type-name-unsized.rs` | in the merged crate the module path is `std_tests::type_name_unsized`, so the expected names are written from `module_path!()` | [`userland/capsule_std_tests/src/type-name-unsized.rs:27`](src/type-name-unsized.rs#L27 "concat!(module_path!(), ") |

A port that matches nothing stops the merge by name, so a refresh after a toolchain bump does not lose one silently [`userland/capsule_std_tests/tools/merge.py:61`](tools/merge.py#L61 "the port {pattern!r} matched nothing"). To refresh, copy `library/std/tests` to a scratch directory, run `python3 tools/merge.py <dir>`, move its `all.rs` to `src/main.rs` and the rest beside it.

## How it runs

The binary is built with `rustc --test`, so its `main` is that of libtest and the `#[test]` functions are the program [`userland/capsule_std_tests/Cargo.toml:10`](Cargo.toml#L10 "Built with rustc --test"), with `std,panic_unwind,test` and `panic = "unwind"` so libtest catches the panic of each test in its own process [`userland/capsule_std_tests/Capsule.mk:8`](Capsule.mk#L8 "CAPSULE_BUILD_STD"), [`userland/capsule_std_tests/Cargo.toml:23`](Cargo.toml#L23 "panic = "). The root runner waits up to 120 s, polling every 250 ms, for `/capsules` to answer, since init starts the capsule before the file service, then calls libtest [`userland/capsule_std_tests/src/main.rs:56-64`](src/main.rs#L56-L64 "fn runner").

The capsule asks CoreExec, IPC, Memory, FileSystem and ProcessSpawn, all required, since a child is started with exactly its rights [`userland/capsule_std_tests/Capsule.mk:24-27`](Capsule.mk#L24-L27 "CoreExec | IPC"). Three extra endpoint pairs, ports 4536 to 4541, serve the copies the process tests start [`userland/capsule_std_tests/Capsule.mk:21-23`](Capsule.mk#L21-L23 "CAPSULE_INSTANCE_ENDPOINTS").

`spawn_proof` starts it after its own checks when `/capsules/std_tests.elf` exists, with `--test-threads=1` and `PATH=/capsules`, and brackets its output [`userland/capsule_spawn_proof/src/parent/children.rs:27-36`](../capsule_spawn_proof/src/parent/children.rs#L27-L36 "pub(super) fn std_tests"):

| Line | Meaning |
|---|---|
| `NONOS std tests START` | the suite is about to start |
| libtest output, ending `test result: ...` | the result: the pass, fail and ignore counts of libtest |
| `NONOS std tests DONE: exit status: N` | the exit status of the suite |
| `NONOS std tests DONE: not started: <reason>` | the spawn was refused; the reason is what std gives for the errno, its raw OS error in the words of glibc (`toolchain/nonos-std/sys/process/nonos/calls.rs`) |

`process_spawning::issue_15149` copies its own ELF into a new directory and runs the copy by a bare name with that directory on `PATH` [`userland/capsule_std_tests/src/process_spawning.rs:12-31`](src/process_spawning.rs#L12-L31 "fn issue_15149"). std looks a bare name up in the `PATH` the child will see [`toolchain/nonos-std/sys/process/nonos/search.rs:17`](../../toolchain/nonos-std/sys/process/nonos/search.rs#L17 "//! A bare program name found as a Unix shell finds it"), [`toolchain/nonos-std/sys/process/nonos/program.rs:39`](../../toolchain/nonos-std/sys/process/nonos/program.rs#L39 "a bare name is looked for in `path`"). Two tests stay ignored by their upstream attributes: `env_home_dir` on targets that are neither `unix` nor `windows` [`userland/capsule_std_tests/src/env_modify.rs:102`](src/env_modify.rs#L102 "not(any(unix, windows))"), and `test_env_get_set_multithreaded` everywhere but under Miri [`userland/capsule_std_tests/src/env_modify.rs:170`](src/env_modify.rs#L170 "any(not(miri)").

## Build and boot

A development image carries the suite only when `nonos.toml` asks for `[store] std_tests` [`tools/nix/image.nix:102`](../../tools/nix/image.nix#L102 "s.std_tests or false"), [`tools/nix/config.nix:261`](../../tools/nix/config.nix#L261 "std_tests = true: the upstream std suite"), and its kernel starts `spawn_proof` only with `nonos-capsule-spawn-proof`, which also puts the files of `spawn_proof` in the store; `spawn_proof` waits for its own image before it starts anything [`userland/capsule_spawn_proof/src/parent/store.rs:18`](../capsule_spawn_proof/src/parent/store.rs#L18 "so the parent asks for its own image").

```sh
userland/capsule_std_tests/run.sh
```

`run.sh` sets `[store] linux = false`, `media = false` and `std_tests = true` and puts `nonos.toml` back on every exit, including an interrupt or an outer timeout [`userland/capsule_std_tests/run.sh:57`](run.sh#L57 "for key, value in"), [`userland/capsule_std_tests/run.sh:42-44`](run.sh#L42-L44 "trap restore EXIT"). It builds a development image with `nonos-capsule-spawn-proof`, boots it under QEMU with 4 vCPUs until `NONOS std tests DONE`, bounded by `BOOT_TIMEOUT` (default 3600 s) and `QEMU_MEM` (default 4G), and prints the `test result:` line from `target/std-tests/serial.log`, failing when there is none [`userland/capsule_std_tests/run.sh:63-70`](run.sh#L63-L70 "python3 tools/nonos-dev-image").

## The result

Booted on a development image from `main`, QEMU with KVM, 4 CPUs, 4 GB, with the suite built `panic=unwind`: 502 passed, 0 failed, 2 ignored, of 504, the line `test result: ok. 502 passed; 0 failed; 2 ignored`. The serial log itself is not kept in the tree; the record below names it by hash. No flake check runs this capsule.

| Record | Value |
|---|---|
| Commit | `59f91981c9`, tree `b107808226` |
| Command | `nix develop --command bash userland/capsule_std_tests/run.sh` |
| Image | sha256 `8453019396dc73945ad8b5e0ba975c7dc1a1e7479b3884d0f2ab2d0307809ed9`, hashed from the cache of the dev tree after the run, no image built between |
| Serial log | sha256 `13af869f1ce0977c2c3c5974f1d0dc23390853a7304e3fa132b5ee098181928e`, `NONOS std tests DONE: exit status: 0` |


The same crate runs on Linux, as the comparison: `cargo test --release --target x86_64-unknown-linux-gnu --bin std_tests -- --test-threads=1`. There the runner first waits its 120 s for a `/capsules` the host does not have, and the `cfg(unix)` tests of the files compile, which NONOS, not a `unix` target, leaves out.
