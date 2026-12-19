# capsule_std_tests

The integration tests of the standard library of Rust (`library/std/tests` in the
rust-src component of the pinned toolchain, nightly-2026-01-16), run as one
NONOS capsule. They are Rust project code under MIT OR Apache-2.0, as this
crate `license` says. Nothing in them is changed but the layout and two
ports, which `tools/merge.py` applies by name (`PORTS`), each teaching a
the expectation of the test about NONOS or the layout, never changing what it
checks:

- `path.rs`: NONOS paths are `/`-separated, as wasi are, so
  `test_push` and `test_set_file_name` take NONOS (`target_vendor = "nonos"`)
  beside wasi where they list the targets whose paths use `/`;
- `type-name-unsized.rs`: the name of a type starts with its module path, which in
  the merged crate is `std_tests::type_name_unsized`, so the expected names
  are written from `module_path!()`.

A port that matches nothing stops the merge by name, so a refresh after a
toolchain bump does not lose one silently.

`tools/merge.py` produced `src/` from that directory: each test file becomes a
module of one crate, the crate-level `#![feature]` attributes move to the
root, and the runner waits of the root for the file store before calling libtest.
`pipe_subprocess` has its own `main` and is left out. To refresh after a
toolchain bump, copy `library/std/tests` to a scratch directory, run
`python3 tools/merge.py <dir>`, move its `all.rs` to `src/main.rs` and the
rest beside it.

The capsule is development-only. spawn_proof starts it with
`--test-threads=1` after its own checks; the summary line of the libtest is the result.
A development image carries it in its store only when nonos.toml `[store]`
asks for `std_tests`, and its kernel starts spawn_proof only with
`nonos-capsule-spawn-proof`, which also puts the four files of spawn_proof in
the store: spawn_proof waits for its own image before it starts anything
(`userland/capsule_spawn_proof/src/parent/store.rs`). When the suite is not
started, the `NONOS std tests DONE: not started` line carries the reason std
gives for the errno of the refused spawn
(`toolchain/nonos-std/sys/process/nonos/refusal.rs`).
`userland/capsule_std_tests/run.sh` sets both,
leaves the Linux tools and the films out to make room, builds the image,
boots it under QEMU until the suite ends and prints its `test result:` line
from `target/std-tests/serial.log`.

## The result

Booted on a development image from `main`, QEMU with KVM, 4 CPUs, 4 GB,
with the suite built `panic=unwind`: 502 passed, 0 failed, 2 ignored, of
504, the line `test result: ok. 502 passed; 0 failed; 2 ignored`.

| Record | Value |
|---|---|
| Commit | `59f91981c9`, tree `b107808226` |
| Command | `nix develop --command bash userland/capsule_std_tests/run.sh` |
| Image | sha256 `8453019396dc73945ad8b5e0ba975c7dc1a1e7479b3884d0f2ab2d0307809ed9`, hashed from the cache of the dev tree after the run, no image built between |
| Serial log | sha256 `13af869f1ce0977c2c3c5974f1d0dc23390853a7304e3fa132b5ee098181928e`, `NONOS std tests DONE: exit status: 0` |

The run before, without the ports, gave 498 passed and 4 failed; each of
the four is below with what changed.

The same crate on Linux, as the comparison: `cargo test --release --target
x86_64-unknown-linux-gnu --bin std_tests -- --test-threads=1` with
nightly-2026-01-16, on a 4-vCPU x86_64 build container, gives 511 passed,
0 failed, 1 ignored, of 512, with the ports (before them, 510 passed and
`type_name_unsized` failed). The one ignored is Miri alone. Linux has
8 tests more: the files' `cfg(unix)` tests, which NONOS, not a `unix` target,
does not compile. On Linux the runner first waits its 120 s for `/capsules`,
which a host does not have, so the run takes 133 s.

| Test | Result | Why |
| --- | --- | --- |
| `path::test_push` | passes, failed before the port | The test expected `/` only under `cfg(unix)`, wasi or SGX, and Windows' `\` on any other target. NONOS is none of those, but its paths are `/`-separated, so it got `foo/bar` where the test wanted `foo\bar`. The port lists NONOS beside wasi. |
| `path::test_set_file_name` | passes, failed before the port | The same expectation: `./foo` against `.\foo`. |
| `process_spawning::issue_15149` | passes, failed before | It reads `PATH` and unwraps it, and spawn_proof started the suite with none. Past that it copies its own ELF and runs the copy by a bare name: std now looks a bare name up in the `PATH` the child will see (`nonos/search.rs`), and starts a program with no certificate, from a process without LocalSign, in the copy form of MkProcSpawn, which the kernel admits as the program of this process byte for byte (A1.1) and refuses for any other (`nonos/program.rs`). A1.1 also needs a one-byte change refused, which this test does not try. |
| `type_name_unsized::type_name_unsized` | passes, failed before the port | It compared `type_name` with `"type_name_unsized::NT"`. Merged into one crate by `tools/merge.py`, the module is `std_tests::type_name_unsized`, so the name has that prefix: an artifact of the layout, not of std. The port writes the expected names from `module_path!()`. |
| `env_modify::env_home_dir` | ignored | Upstream ignores it on every target that is neither `unix` nor `windows` (`#[cfg_attr(not(any(unix, windows)), ignore)]`). |
| `env_modify::test_env_get_set_multithreaded` | ignored | Upstream ignores it everywhere but under Miri (`#[cfg_attr(any(not(miri), target_os = "emscripten"), ignore)]`). |
