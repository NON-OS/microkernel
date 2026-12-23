# nonos_tokio

The integration tests of the vendored tokio (`userland/vendor/tokio/tests`),
built for NONOS as the program `tokio-test` and run one test at a time.
The source is the package `userland/upstream-src/tokio-suite`; this
directory holds its Linux reference and the check of its runner.

## What it runs

- Every test file of tokio that needs no crate beside tokio: 49 files,
  each as it is, through `#[path]`, grouped by what they test
  (`tests/files/`). Files that need `tempfile`, `libc`, `nix`,
  `futures`, `tokio-test`, `tokio-stream`, `tokio-util`, `async-stream`,
  `mockall` or `futures-concurrency` are left out: none of those crates
  is in the lock. A file whose cfg leaves NONOS out (`unix`, `windows`,
  `panic = "unwind"`) gives no tests on NONOS.
- tokio with every feature but `parking_lot`, plus `test-util`, so the
  crates are those of `tokio-smoke` and the package takes its lock, built
  with `--locked`. The test files gate themselves on the features of tokio
  (`feature = "full"`, `"sync"`), which here are features of the package.
- libtest from source (`-Zbuild-std=std,test,panic_abort`) and a runner of
  its own through `custom_test_frameworks`
  ([`suite.rs:28`](../upstream-src/tokio-suite/tests/run/suite.rs#L28 "all")).

## Records

`tokio-test` runs from the first test, `tokio-test N` from test N and
`tokio-test resume` from the place in `/tmp/tokio-test.at`
(`TOKIO_TEST_ROOT` moves it), with the records of the zig-std runner:
`RUN N NAME`, then `PASS NAME`, `FAIL NAME (WHY)`, `SKIP NAME: WHY`,
`CRASH NAME` on a resume for a test that ended the process or was
stopped, `BATCH` once a batch has run 240 s (`TOKIO_TEST_BATCH` changes
it), and a final `SUMMARY total T pass P fail F crash C timeout 0 skip S`.
A name is `module/test`, since `nonos_libc_compare` reads a name up to the
first colon
([`record.rs:17`](../upstream-src/tokio-suite/tests/run/record.rs#L17 "name")).

A NONOS program aborts on a panic (`panic-strategy` of
`userland/x86_64-nonos-user.json`), so a failed test ends the run. The
panic hook writes its FAIL record and moves the place past it first
([`hook.rs:38`](../upstream-src/tokio-suite/tests/run/hook.rs#L38 "failed")),
so the next resume goes on after it; a test that was running when the
process ended any other way is a CRASH
([`place.rs:75`](../upstream-src/tokio-suite/tests/run/place.rs#L75 "begin")).
A test marked `#[ignore]` and one that must panic and go on are skips
with that reason
([`suite.rs:73`](../upstream-src/tokio-suite/tests/run/suite.rs#L73 "verdict")).

## Checks

- `host.sh OUT`: the package for the build machine, the Linux reference,
  built as NONOS builds it (the same vendored tokio and mio, the same
  lock, `panic=abort`, libtest from source); socket2 alone is the release
  the lock names, as the NONOS shim speaks only net.sockets.
- `check.sh [OUT]`: `runner-fixture`, the same runner over
  `tests/fixture/cases.rs` of the package, held to
  `fixture/records.expected`: a pass, a failed assertion, an ignored test,
  one that must panic, one that ends the process, a panic on another
  thread, the summary and its replay, a start from N, one past the last,
  a batch, and two place files that are not one. Then `tokio-test` runs to
  its summary on Linux and gives `tokio-test.expected`:
  `SUMMARY total 176 pass 164 fail 0 crash 0 timeout 0 skip 12`. The 12
  skips are tests that must panic and go on.

## Size

Built for `x86_64-nonos-user`, `tokio-test` is 1306584 bytes, and 915728
stripped.

## Not done yet

- No capsule carries `tokio-test` yet, so it has not run on NONOS.
- The aarch64 program is not built.
