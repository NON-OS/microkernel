# nonos_proofs_affected

Finds every test lane of the tree, works out which ones a change reaches,
and builds and tests them. `nonos-ci/local-checks.sh` runs it on each change, and the nightly run
(`.github/workflows/ci-proofs-all.yml`) runs it on every crate.

```
python3 -m tools.nonos_proofs_affected [--base origin/main] [--list] [--fresh]
python3 -m tools.nonos_proofs_affected --all
```

`tools/nonos-proofs-all` is the nightly run as one command, for a runner
while GitHub Actions is off on this repository.

- `discover.py` finds every directory named `*_proofs` that holds a
  `Cargo.toml`, wherever it is (`nonos-bootloader/boot_proofs` too). It
  skips `fuzz/`, `target/` and `third_party/`, so a new crate cannot be
  left off a list. Each key of `tools/nix/test-lanes.json` is a lane too,
  as `tools/nix/checks.nix` runs it: the crate with the arguments the file
  gives it, and a `<dir>+<feature>` key that crate again with the feature.
- `inputs.py` works out what one crate compiles or reads: its own
  directory, its path dependencies (through their own manifests), and
  every file a source names by `#[path]`, `include_str!`,
  `include_bytes!` or a string after `CARGO_MANIFEST_DIR`. A mounted
  module directory counts whole, since a module may have children.
- `affected.py` takes the files that differ from the base and keeps each
  crate whose inputs hold one of them.
- `given.py` says which files below those inputs a test can read. A page no
  source names, and a crate nested in another such as its `fuzz/`, are left
  out, as `tools/nix/src.nix` leaves them out of the same tests by
  `tools/nix/inputs.json`. A crate that table does not list keeps them all.
- `__main__.py` runs `cargo test --quiet --locked` in each crate. All of
  them share one target directory, `NONOS_PROOFS_TARGET`, by default
  `target/proofs-host`, so the dependencies they share build once. It
  exits 1 when any crate fails, and prints the whole output of each
  crate that fails; after its last line, beside the crates that failed,
  it names each failing test with its panic lines, so a log that keeps
  only its end still says which test failed and why. Builds carry no incremental state and no debug info,
  and the shared directory is emptied whenever its disk falls under
  3 GiB free, once no built test is left to run.
- `pool.py` builds the crates one cargo call at a time, each with every
  core, so no call waits on the lock of another, and tests them side by
  side. Cargo's runner during the build is `record.py`, which writes each
  test binary down with the arguments, directory and environment cargo
  gave it; the binaries of a crate then run in that order, one after the
  other, stopping at the first that fails, while cargo builds the next
  crate. A crate that starts a software TPM, or whose tests took 30 s of
  processor time on the last run here, runs alone with every job. A
  crate with a test that holds a time measured on the real clock under a
  limit runs alone too, one test at a time: beside other crates such a
  test measures the load of the machine, and its limit stays as it is.
  Any other takes one job and the memory its tests last held. A crate also
  fails when its build warns in its own package, mounted sources
  included: the flake's clippy holds every proof crate to `-D warnings`,
  so a kernel or capsule source a crate mounts by `#[path]` can break its
  flake check from outside it. The warnings are read from the build the
  tests need, in cargo's JSON messages, so a change that reaches hundreds
  of crates costs no second build; the crates `checks.nix` does not lint
  whole (`lintNone`, `lintLib`) are not held to them, and the warnings of
  a path dependency are shown and not counted, as clippy counts them.
- `inputs.py` also names what a crate mounts as its own source, without
  its path dependencies: `nonos-ci/lint_changed.py` runs clippy itself on
  each crate that holds or mounts a changed file.
- `budget.py` reads the jobs and memory from the machine: the cores this
  process may use and the memory free now, each under its control
  group's limit, less 1 GiB per job for the build beside the tests.
  `NONOS_PROOFS_JOBS` sets the jobs by hand. With no reading of memory,
  one crate tests at a time.
- `state.py` keeps what the runs learn of each crate (processor time and
  peak memory) for one host, one user and one checkout, under
  `XDG_CACHE_HOME` (or `~/.cache`) or `NONOS_PROOFS_STATE`, and never
  inside the checkout.

- `passed.py` names a crate that passed within a day on the same inputs
  instead of running it again: the same git blob for every file
  `tools/nix/inputs.json` lists or `inputs.py` finds for the crate, the
  same compiler and the same variables. A crate with an uncommitted change in the tree, one that
  needs a TPM and one the table does not list always run, and so does every
  crate under `--fresh` and `--all`.

What a test reads at run time counts as well (`inputs.tested`): a relative
path that climbs out of the crate, where cargo test runs it, or one after
`CARGO_MANIFEST_DIR`. A string that names a folder above the crate (the root,
`userland/`) is where the test joins other names, so each string of the crate
that names a path below that folder counts too. A crate that reads a whole
top-level directory this way (`arch_reach_proofs` walks `src/`) runs on any
change below it, unless its tests are too slow for that:
`walkers.txt` keeps such a walk out with a line and its reason, and a line
whose crate walks that directory no more fails, so the list only shrinks.
What no string names, such as a path a macro assembles, the nightly run
covers. A crate
`tools/nix/checks.nix` runs against a software TPM (`needsTpm`) runs inside
`nix develop` when `swtpm` is not on PATH. On a host with neither the TPM tools nor `nix`, such a crate fails with one
line saying so. A crate checks.nix runs in the forge box (`needsBox`) needs
an unprivileged process to map itself into namespaces of its own; where the
machine refuses that (`unshare --map-root-user`), the crate fails after its
build with one line naming the refusal and the sysctl that allows it, and
none of its tests runs.
`test_affected.py` plants each kind of input in a small tree; `test_pool.py`
runs the side-by-side run over crates a stand-in cargo builds; and
`test_mutants.py` breaks each rule of `mutants.json` in a copy and needs
the suites to fail.
