# ADR 0006, plan: the files, tests and reverts of the registry entry

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
5, trust path, with the [entry](0006-clang-lld-image-bound-plan-entry.md)
page: what the unit built, each test and each revert it catches. Built is
not booted: every answer below is a host test or a prediction.

## Files

- Kernel: `start_caps.rs` and `release_strip.rs` (new), `lang_tests.rs`,
  `mod.rs`, `spec.rs`, `run.rs`, `model_fetch/mod.rs` and
  `model_fetch/spawn.rs` of `src/userspace/tool_capsules/`.
- Manifests: the `Capsule.mk` of `capsule_cc_test` and
  `capsule_rustc_test`; `tools/nix/capsules-dev.json`, regenerated.
- Scripts: `check_tool_start_caps.py`, `cap_audit_local_sign.py`, the
  reader both share, `tool_entries.py`, the site lists of the second,
  `local_sign_sites.py`, the gate and number reader of the first,
  `tool_gates.py`, the Rust reader `tool_code.py`, the pin of the
  release strip `tool_release_strip.py`, and the plants of each self-test,
  `tool_start_caps_plants.py` and `cap_audit_local_sign_plants.py`, all
  under `scripts/`; `nonos-ci/run-static-checks.sh` and
  `tools/nix/checks.nix` run them.
- Tests: `test_cc_test_dev_caps.py` and `test_cc_test_unregistered.py`
  (new) and `test_dev_caps.py` in `tools/nonos_dev_image_tests/`; the
  reader and tests of `userland/kernel_proofs/src/dev_serial/`, with
  `strip_tests.rs`, which reads `release_strip.rs`; `tool_glue.rs` and
  `tool_exempt.rs` of `userland/spawn_bound_proofs`.

## Tests

- `dev_serial` of kernel_proofs: the reader evaluates `tool_start_caps()`
  as the pair once the source of `start_caps.rs` and the gate of its
  module are read, and fails an entry that names it on a kernel without
  `nonos-dev-attest`, which does not compile it. On a development kernel
  cc-test and rustc-test alone ask both bits and each development
  manifest offers both, so the formal `install_caps`, which has no mask
  term, gives them past the sandbox and Debug. In the kernel the mask of
  the install words keeps them only on a start by a caller
  ([`src/userspace/tool_capsules/run.rs:75`](../src/userspace/tool_capsules/run.rs#L75 "StartedBy::Caller"));
  the kernel run of a tool loses both
  ([`src/userspace/tool_capsules/run.rs:109`](../src/userspace/tool_capsules/run.rs#L109 "StartedBy::Kernel"),
  [`sign_mask.rs:46`](../src/security/local_build/sign_mask.rs#L46 "cleared")).
  A release kernel asks neither. Fails on main.
- `strip_tests.rs` of `dev_serial`, five tests: the strip is the pair; a
  release start of any caps keeps all but the pair and a development start
  keeps all; `start_request` follows the feature of the build; every entry
  of a release kernel, with the pair added after it as the `caps |=` of
  libc-test does on a development kernel, starts without it, and on a
  development kernel cc-test and rustc-test alone keep it; every
  `requested_caps` of the tool tree, two, is set by `start_request`, and
  both MkToolRun bounds weigh it. Run with and without `nonos-dev-attest`.
- `test_cc_test_dev_caps.py`: the release catalogue offers neither bit to
  either tool; the development set adds exactly both; `tool_start_caps`,
  its module and its import are held to `nonos-dev-attest`, and it is the
  pair; the two entries, and no other, ask it under that gate. Fails on main.
- `test_dev_caps.py`: a development seal grants cc-test and rustc-test
  both bits, and a release seal neither. Fails on main.
- `check_tool_start_caps.py --self-test`: 43 plants, each caught,
  among them a `not()` arm that grants ProcessSpawn to every tool in a
  function that also holds the gate, an entry with `(1 << 44)` or
  `start_rule::LOCAL_SIGN`, a cfg of `not()` or `any()`, and a caps line
  of a `Capsule.mk` with a trailing comment or with no number. Of them, 23
  pass the scripts of unit 5: a gate in a block comment, in a raw string of
  a doc attribute, on a sibling match arm or on a parameter; a caps line by
  override, export, `::=`, `!=`, define or an include; and the strip
  reverts below. `cap_audit_local_sign.py --self-test`: 16 plants, each caught,
  among them a holder by the const `LOCAL_SIGN` or by `(1 << 33)`, a
  `CAPSULE_DEV_OPTIONAL_CAPS` with a trailing comment, and a row of
  `capsules-dev.json` that gains or loses the bit. Both fail on main,
  where neither script is.
- `test_cc_test_unregistered.py`: on every run, the entry of cc-test needs
  its feature, and the judge of the guest log passes a run with both bits
  taken and fails a run that kept a bit, lacks a line of the mask, or was
  ended other than once. Booted, a guest job: the log of the run of the
  entry page, named by `NONOS_CC_TEST_UNREGISTERED_LOG`, judged the same.

## Reverts caught

Each was planted in the tree, the two scripts, the three Python tests and
the `dev_serial` tests run on it, and the tree restored:

- `tool_start_caps` asking Debug too: `check_tool_start_caps.py`,
  `test_cc_test_dev_caps.py` and six `dev_serial` tests fail;
- `spec.rs` asking `self.caps`, `run.rs` bounding `tool.caps` or `CAPS`,
  the fetcher asking `CAPS` or `REQUEST` made `CAPS`, the strip without
  ProcessSpawn, its cfg made `true`, its module held to the feature, a
  third bit name in it, the assert of `start_caps.rs` gone, or a new
  `requested_caps` past it (a field, a shorthand, a space before the
  colon): `check_tool_start_caps.py` fails; the first fails one
  `strip_tests` test, the strip without ProcessSpawn four;
- a holder of LocalSign past the list (the desktop shell asking the bit):
  `cap_audit_local_sign.py` fails;
- the bits in the required caps of the `Capsule.mk` of cc-test:
  `check_tool_start_caps.py` and one `dev_serial` test fail;
- the cc-test entry held to its feature with no `nonos-dev-attest`:
  `check_tool_start_caps.py`, two Python tests and three `dev_serial`
  tests fail;
- a third entry, go-std, asking `tool_start_caps`:
  `cap_audit_local_sign.py`, one Python test and two `dev_serial` tests
  fail;
- `CAPSULE_DEV_OPTIONAL_CAPS` gone from rustc-test: both scripts and three
  `dev_serial` tests fail;
- the module `start_caps` held to a tool feature alone:
  `check_tool_start_caps.py`, one Python test and six `dev_serial` tests
  fail;
- the gate of the ProcessSpawn libc-test asks in `dev_tools.rs` dropped:
  `check_tool_start_caps.py` fails;
- the `not(feature = "nonos-dev-attest")` arm of `configure_embedded`
  granting ProcessSpawn to every tool: `check_tool_start_caps.py` fails.

## Open

- The guest job is not run here: no machine of this lane boots an image.
  Its run needs a cc-test that asks `MkLocalSign`; cc-test asks it in no
  step today, so the job probes it from a step of its own until the step
  `run.routes` of unit 8.
- A kernel built with `nonos-capsule-cc-test` or
  `nonos-capsule-rustc-test` needs their sealed artifacts, which a plain
  tree lacks; `cargo check` ran with and without `nonos-dev-attest`, and
  the two entries and the `start_caps.rs` assert were read, not compiled.
- `cap_audit_local_sign.py` reads a file of `src/` for the variant, the
  const `LOCAL_SIGN` and a shift by 33, not for a hex literal with bit 33
  set, which many unrelated masks and addresses of `src/` carry; such a
  literal is caught only inside the tool lists, by
  `check_tool_start_caps.py`, and in a `Capsule.mk` or a catalogue.
