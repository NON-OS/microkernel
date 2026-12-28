# Tests and proofs: Static checks

Part of [Tests and proofs](tests-and-proofs.md).

## Static checks

Four checks read the whole tree, each built by `static`:

- `static-hygiene` runs the stub, lint-switch, unreachable-export, driver-proof
  and dark-feature scans, each after its own self-test where it has one
  (`scripts`, [`tools/nix/checks.nix:295-301`](../../tools/nix/checks.nix#L295-L301 "scripts")).
- `static-abi` holds the syscall ABI to its declaration and to its stable set,
  and checks capsule ports, the handoff mirror, capability tables, prebuilt
  binaries, the assumption list, Linux and Wayland coverage and the mutation
  results, among others (`scripts`, [`tools/nix/checks.nix:295-308`](../../tools/nix/checks.nix#L295-L308 "scripts")).
- `static-tree` runs `nonos-ci/run-static-checks.sh`, the grep gates over the
  whole tree (`static`, [`tools/nix/checks.nix:289-292`](../../tools/nix/checks.nix#L289-L292 "static")). Its `fail_with` records
  a failure and lets the script carry on, so one run reports every gate that
  fails ([`nonos-ci/run-static-checks.sh:15-17`](../../nonos-ci/run-static-checks.sh#L15-L17 "fail")).
  In the flake it sets `NONOS_STATIC_IN_FLAKE`, which skips the blocks
  `static-hygiene` and `market-catalogue-mutants` run on the same system, the
  tool suites among them; a plain run of the script runs every block.
  `scripts/check_tool_suites.py` fails when a skipped block holds anything
  those two checks do not run, or when a test file is left in no check: any
  `test_*.py`, `*_test.py`, `test_*.sh` or `*_test.sh` under `benchmarks`,
  `tools`, `scripts`, `nonos-ci` and `verification` must be started by
  `checks.nix`, `run-static-checks.sh`, the landing gate or a workflow, or be
  named with its reason in `scripts/baselines/unstarted-tests.txt`, a list
  that only shrinks. The tests a benchmark task seals to grade the answer of
  an agent are not suites of the tree. The landing gate runs, with `--changed`, each
  suite whose folder names a walk (`*.steps`) the change edits or globs for
  walks, and each suite of `tools` and `nonos-ci` with a changed input: a file
  of its folder, a path a string of its Python names, or a package of `tools`
  it imports. It runs as well each `check*.sh` the static run starts whose
  script, arguments, or the scripts and `tools` packages it runs, changed.
- `static-evidence` regenerates `verification/evidence/EVIDENCE.json`, fails on
  any difference, requires `sorry_count` to be zero and runs the
  proven-functions ratchet ([`tools/nix/checks.nix:237-242`](../../tools/nix/checks.nix#L237-L242 "source")).

Many gates compare against a
[baseline](../overview/glossary-amnesic-boot.md#baseline). In `scripts/`, `run`
fails when a site is not in the committed list ([`scripts/gate.py:58-91`](../../scripts/gate.py#L58-L91 "run")), and
`identity` matches a site by its file and name, not its line, so editing code
above a site does not make it new ([`scripts/gate.py:30-46`](../../scripts/gate.py#L30-L46 "identity")). The counting
baselines in `nonos-ci/baselines/` fail when a count grows and ask you to update
`baseline_file` in the same pull request when the growth is intended
([`nonos-ci/check-baseline.sh:14-20`](../../nonos-ci/check-baseline.sh#L14-L20 "baseline_file")).

Each gate in `scripts/` runs on its own:

```
python3 scripts/check_allows.py --self-test
python3 scripts/check_allows.py
python3 scripts/check_driver_proofs.py
```

The tree-wide script takes longer:

```
NONOS_STATIC_SKIP_KEYS=1 bash nonos-ci/run-static-checks.sh
```

One gate compares the public key of the market operator in `.keys/` with the bytes
it must hold. With `NONOS_STATIC_SKIP_KEYS=1` that gate checks the
shape of the trust list and opens nothing under `.keys/`; every session runs it that way. The run of the project, without it, compares the bytes. `nonos-ci/check-skip-keys.py` holds
both sides.

## Kani

Crates under `userland` hold 109 Kani harnesses, counted as `harnesses`
([`verification/evidence/EVIDENCE.json:22`](../../verification/evidence/EVIDENCE.json#L22 "harnesses")); `nonos-attest-path` and
`nonos-bootloader/boot_proofs` hold five more. The `kani` job checks
`userland/fs_proofs` with Kani 0.67.0 (`.github/workflows/verify.yml:62-72`). A
second job runs `cargo kani` in fifteen more proof crates, from `kernel_proofs`
to `arch_paging_proofs`, then in `nonos-attest-path` and
`nonos-bootloader/boot_proofs` (`.github/workflows/verify.yml:106-122`). 28 of
the 109 sit in crates neither job runs: `stark_proofs`, `crypto_proofs`,
`nonos_mac`, the three `nonos_nox_*` crates and `shield_core`.

```
cd userland/fs_proofs
cargo kani --output-format terse
```

Not tested in this release.
