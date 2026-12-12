# ADR 0007, tests: the host tests, the flake check, the files and the booted run

Part of [ADR 0007](0007-dev-set-scoped.md), status accepted with conditions. Everything on this page is proposed unless it cites main.

## The functions of dev_scope.py

A new `dev_scope.py` in `tools/nonos_seal` holds:

- `dev_rows()`: the `dev_only` rows of `tools/nix/capsules.json`, read in full.
- `slugs(step, attr)`: `<attr>.devCapsuleSlugs` by `nix_json`, as a set; it exits on a value that is not a list or on a slug that is no `dev_only` row.
- `require(capsules_out, catalogue, cfg)`: the slugs of the farm equal the catalogue; the list holds every `dev_only` capsule whose feature is in `cfg["enabled"]` and every one a group of `store_groups.packed(cfg, cfg["enabled"])` names ([`tools/nonos_preflight/store_groups.py:32`](../tools/nonos_preflight/store_groups.py#L32 "packed")).
- `prune()`: removes the certificate, manifest and trailer of each `dev_only` capsule not in `SCOPE`, then stages the removal with `keys.stage(f"{keys.TRUST}/capsules")` before it returns, so a seal that stops later leaves it staged.
- `release_clean()`: walks `nonos-data/trust/capsules` and exits on the first record of a `dev_only` row, with the message of the [plan](0007-dev-set-scoped-plan.md).
- `refuse_store(groups, wanted, rows)`: the refusal of the [trust](0007-dev-set-scoped-trust.md) page; the scope is `SCOPE` on a development seal and the empty set on a release.

## Host tests

`scripts/check_seal_dev_refusal.py` is unchanged and must still pass its 7 cases and 3 mutants: the carried farm keeps the name it refuses. The new tests go in a new `test_dev_scope.py` in [`tools/nonos_dev_image_tests`](../tools/nonos_dev_image_tests), with the seal harness in a second new file, `test_dev_scope_seal.py`, both run by the flake check that runs that directory ([`tools/nix/checks.nix:339`](../tools/nix/checks.nix#L339 "nonos_dev_image_tests")). Each catches the mutant or change named beside it.

| Test | What it catches |
|---|---|
| a development catalogue with SCOPE {cc-test} holds the 170 and cc-test, and no other `dev_only` | the scope term dropped from the catalogue line |
| a development catalogue with no SCOPE exits | a fallback to the whole set when SCOPE is None |
| a development catalogue with an empty SCOPE holds the 170 and no `dev_only`; `require` then exits naming attack, echo, sh and shield-vectors | an empty list taken as the whole set; the group half of `require` removed |
| a release catalogue with a SCOPE exits, and with none holds no `dev_only` entry | `DEVELOPMENT and` dropped |
| `slugs` with `nix_json` stubbed asks for `<attr>.devCapsuleSlugs`, returns its set, and exits on a string, on a dict and on a slug that is not `dev_only` | a wrong attribute or an unchecked answer |
| `require` exits on a farm missing a carried slug, and on a farm holding one not carried | either half of the set compare removed |
| `require` exits, naming cc-test, when `enabled` holds `nonos-capsule-cc-test` and the list and the farm agree without it | the enabled subset check removed |
| `require` exits, naming std-tests, when `[store] std_tests` is on and the list and farm agree without it | the group subset check removed |
| `prune`, in a temporary git tree with a committed record of echo and of a capsule that is not `dev_only`, removes the three files of echo when echo is not in SCOPE, keeps every other, and `git diff --cached --name-status` shows the three as `D` | the `dev_only` test or the scope test dropped; the staging removed |
| `release_clean` exits on a tree holding the trailer of echo, naming it, the `git restore` command and `tools/nonos-dev-image`; it returns on a tree holding only records that are not `dev_only` | the walk removed; a message with no remedy |
| `store_entries` with a one-entry catalogue that leaves echo out exits on the `dev` group when echo is not in SCOPE, at the ELF of echo | the store refusal removed, or mutant 23 |
| the same at each trust path: a group holding only the `cert` path of echo, only its `manifest` path, only its `trailer` path | the match on `cert`, `manifest` or `trailer` dropped |
| the same at another file under `userland/capsule_echo/target/`, and at the ELF spelled `./userland/...` and with a `//` | the `<dir>/target/` match or the normalisation dropped |
| `store_entries` called directly, with `nonos-capsule-java-test` in `enabled` and java-test not in SCOPE, exits at `target/upstream-java-test/share/java-test.pack`; there is no `[store]` key for it, and through the seal `require` stops first | the `target/upstream-<slug>/` match dropped |
| a release `store_entries` with SCOPE None and a group naming the ELF of echo exits naming echo, with no TypeError; the release cases of `test_store_zoneinfo.py` and `test_store_java_test.py` still pass | the release scope read from SCOPE |
| for each synthetic case of the flake check, the groups `store_entries` walks equal `store_groups.packed` | the seal and `packed` drifting |
| `unchanged_since` answering `None` writes HEAD to `COMMIT` | `is True` relaxed to truth |
| a development seal with unchanged sources keeps `COMMIT`; a release seal writes HEAD | the `DEVELOPMENT` guard of the rule |

## The seal harness of test_dev_scope_seal.py

No test runs `nonos_seal.__main__.main` today. The harness runs it in a temporary git tree holding a small `capsules.json` and `store.json` and a `nonos-data/trust/capsules` with chosen records, with `sys.argv` set to `--profile` and `--out` in that tree. It stubs, by `unittest.mock.patch` on `nonos_seal.__main__`: `preflight`, `Tools`, `nix_json` (the `cfg` of the case), `nix_build`, `market`, `market_inputs`, `go_tests` (`prepare` returns no entry), `current_capsules` (a farm of the case and `kept` False) and `release_set`; and `nonos_seal.dev_scope.nix_json` for the list. `store_fit.store_fits` is replaced by a recorder that notes which trust files exist and which `dev_scope` calls ran, then raises a stop exception the test expects, so nothing after it runs.

| Case | What it catches |
|---|---|
| development: by `store_fits`, the record of a capsule not carried is gone and `require` and `prune` ran | mutants 19 and 20 |
| release: `release_clean` ran before `store_fits`; with a `dev_only` trailer in the tree the seal exits before `store_fits` | mutants 21 and 22 |
| development: `release_clean` did not run | `release_clean` called on both branches |

## The dev-scope flake check

A new check `dev-scope` in `tools/nix/checks.nix` writes one JSON file from evaluation and runs a new `check_dev_scope.py` in `scripts` on it, with `capsules.json`, `store.json` and `tools/nonos_preflight` in its source.

- **Every output that is not a release.** For each profile and its development twin, resolved as `tools/nix/profiles.nix` resolves them, every case with `release` false: `dev`, `selftest`, `gauntlet`, `lab`, `city`, `records`, `recon-lab` and each `<profile>-dev`, `selftest-dev` among them. Each records its `store`, `enabled` and the `devCapsuleSlugs` of its artifacts output.
- **Synthetic cases.** Each of those configurations again with `store.std_tests`, with `store.wasm_spec`, with `nonos-capsule-spawn-proof` added to `enabled`, and with `nonos-capsule-java-test` added, each recording `image.devCarried` of it.
- **The rule.** For each case the script requires the list to equal the `dev_only` slugs whose feature is enabled, together with the `dev_only` slugs named, by the keys `storeNames` uses, by the groups `store_groups.packed` chooses. It also requires that no `dev_only` row shares its `dir` with another row and that every `store.json` file is in normal form.
- **Releases.** Each release output has no `devCapsules` attribute, and `builtins.tryEval` of `embedded`, and of `kernelReady`, on `standard` with each of tide, spawn-proof, city and records added fails, while on `standard` itself it succeeds; the `kernelReady` case catches mutant 24 by behaviour.
- **The closure.** The check takes `exportReferencesGraph` of `selftest-dev.drvPath` and of `selftest-dev.devCapsules.drvPath`, the derivation closure with nothing built, and the script refuses any `nonos-capsule-<slug>` or `nonos-capsule-<slug>-dev` derivation for a `dev_only` slug outside the list of `selftest-dev`.

Its self-test feeds altered JSON and must refuse each: `carried` reading features alone (the four of the `dev` group missing), `carried` true for every `dev_only` (26 added on `dev`), `storeNames` matching manifests alone (java-test missing in the java-test case), and a closure holding `nonos-capsule-cc-test-dev`.

## Files of the implementation unit

`tools/nix/image.nix`, `tools/nix/artifacts.nix`, `tools/nix/checks.nix`, `tools/nonos_seal/capsules.py` (and its `attr()` docstring), `tools/nonos_seal/__main__.py`, `tools/nonos_seal/enrolled.py`, `tools/nonos_seal/store.py`, a new `dev_scope.py` in `tools/nonos_seal`, `scripts/dev_capsule_set_pins.py`, a new `check_dev_scope.py` in `scripts`, the two new test files, and the existing host tests of `tools/nonos_dev_image_tests` that call the development catalogue or the store without a scope, each setting `capsules.SCOPE` for its case and restoring it as it restores `DEVELOPMENT` (`test_dev_caps.py`, whose `sealed(True)` sets every `dev_only` slug, since it compares the whole development catalogue to the release one; `test_store_std_tests.py` the four `dev` group slugs and std-tests; `test_store_wasm_spec.py` those four, wasm-spec and wasm; `test_store_java_test.py` those four and java-test; `test_store_launcher.py` those four, spawn-proof and std-tests; `test_store_zoneinfo.py` those four). Text that names the whole set for a development image: `tools/nonos_dev_image/README.md`, `tools/nix/README.md`, [`docs/build/dev-mirror.md:45`](../docs/build/dev-mirror.md#L45 "capsules-dev"), the `--capsules` help of [`tools/nonos_preflight/__main__.py:103`](../tools/nonos_preflight/__main__.py#L103 "capsules-dev") and the comment of [`nonos-mk/capsule.mk:176`](../nonos-mk/capsule.mk#L176 "capsules-dev"). Then `python3 tools/nix/inputs.py` for the new files. Nothing under `nonos-data/trust` of the checkout changes.

## Booted run (a guest job)

On the implementation commit: `tools/nonos-dev-image --profile selftest`, then the self-test boot. Expected: the seal log says it enrolls 174 capsules, and the closure check above holds that no `target/upstream-*` tool but those the profile carries is built, so the log is not the proof. The boot passes as on main. Then `tools/nonos-dev-image --profile selftest --with-feature nonos-capsule-zig-test`: 175 enrolled, a new root, zig-test runs; and the first command again gives the first root byte for byte. The recon-lab lane seals in a shallow clone, so its next run after the change exercises `unchanged_since` answering `None`: `COMMIT` names HEAD.
