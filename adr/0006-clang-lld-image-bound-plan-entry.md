# ADR 0006, plan: the registry entry of the tools and its checks

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
5, trust path, built in the files this page cites by line; its files,
tests and reverts are on the
[entry tests](0006-clang-lld-image-bound-plan-entry-tests.md) page. Built
is not booted: every answer below is a host test or a prediction.

## Unit 5: the registry entry and its checks

- The entries of cc-test and rustc-test
  ([`lang_tests.rs:91`](../src/userspace/tool_capsules/lang_tests.rs#L91 "SANDBOX_CAPS"),
  [`lang_tests.rs:102`](../src/userspace/tool_capsules/lang_tests.rs#L102 "SANDBOX_CAPS"))
  are `SANDBOX_CAPS | serial_debug_cap() | tool_start_caps()`, with
  [`tool_start_caps`](../src/userspace/tool_capsules/start_caps.rs#L17 "tool_start_caps")
  LocalSign and ProcessSpawn under `cfg!(feature = "nonos-dev-attest")` and
  0 otherwise. It lives in `start_caps.rs`, not `spec.rs` as first
  planned: `spec.rs` is at 124 lines. Its module is held to
  `nonos-dev-attest` with one of the two tool features
  ([`src/userspace/tool_capsules/mod.rs:62`](../src/userspace/tool_capsules/mod.rs#L62 "start_caps")),
  so no build compiles it unused. The two bits join
  `CAPSULE_DEV_OPTIONAL_CAPS` of both `Capsule.mk` files
  ([`Capsule.mk:35`](../userland/capsule_cc_test/Capsule.mk#L35 "CAPSULE_DEV_OPTIONAL_CAPS"),
  [`Capsule.mk:35`](../userland/capsule_rustc_test/Capsule.mk#L35 "CAPSULE_DEV_OPTIONAL_CAPS")),
  never the release catalogue, as `scripts/check_thread_redirect_cap.py`
  holds another bit; `tools/nix/capsules-dev.json` gains both rows.
- `scripts/check_tool_start_caps.py` fails on an entry under
  `src/userspace/tool_capsules/` that names either bit other than through
  `tool_start_caps`, or asks it under a cfg that is not the feature
  `nonos-dev-attest` or a term of `all()`; on other code of a tool list
  that names either bit (variant or const) outside a block or item such a
  cfg opens; on either bit written as a literal or a shift; on
  `tool_start_caps` other than the pair or its module with no gate; and on
  either bit in a release field of the two `Capsule.mk` files or of
  `capsules.json`. The reader of a `Capsule.mk`
  ([`scripts/tool_entries.py:83`](../scripts/tool_entries.py#L83 "mk_fields")) reads
  `KEY := n`, `=`, `+=` and `?=` with one number; any other line naming a
  caps key (override, export, define, `::=`, `!=`, a continued line)
  and an include of any file but `nonos-mk/capsule.mk` read as every bit,
  so they fail closed.
  Rust is read with comments, block comments too, gone and a string that
  could read as code made empty
  ([`tool_code.py:31`](../scripts/tool_code.py#L31 "code")); a gate counts
  only as an outer attribute of a bare block or of an item (fn, impl, mod,
  const, let) with no attribute after the keyword
  ([`tool_gates.py:60`](../scripts/tool_gates.py#L60 "gated_at")), not on a
  sibling match arm or a parameter.
  `scripts/cap_audit_local_sign.py`, beside `scripts/cap_audit.py`, lists
  the holders of LocalSign: the three holder kinds, each with its spawn
  site and `Capsule.mk`, and the two registered tools; it fails on one
  more, and on one gone, in a `Capsule.mk`, `capsules.json`,
  `capsules-dev.json` or a file of `src/` that names the bit by the
  variant, the const `LOCAL_SIGN` or a shift by 33. Both run with their self-tests, the plants of
  `tool_start_caps_plants.py` and `cap_audit_local_sign_plants.py`, in
  `nonos-ci/run-static-checks.sh`
  ([`nonos-ci/run-static-checks.sh:5233`](../nonos-ci/run-static-checks.sh#L5233 "check_tool_start_caps"))
  and in the flake check `static-abi`
  ([`tools/nix/checks.nix:463`](../tools/nix/checks.nix#L463 "check_tool_start_caps")).
- `test_cc_test_unregistered.py`, booted, a guest job: on a development
  image built without `nonos-capsule-cc-test`, the Terminal starts a
  dev-sealed cc-test by the signed form; it holds neither bit 33 nor bit
  44, and `MkLocalSign`, outside its declared word, ends it with SIGSYS,
  status 159 ([`src/syscall/contract/dispatch.rs:62`](../src/syscall/contract/dispatch.rs#L62 "end_if_undeclared")).
  Unit 6 changes its start to EPERM
  (amendment A5).

## The release strip

Both scripts read text, so a `caps |=` of a tool list naming a const from
outside the tool lists, or one defined twice under inverted cfgs, can
reach either bit past them. The kernel closes that: without
`nonos-dev-attest` every start the tool tree forms asks neither bit, and
the install mask takes both from every process of a tool namespace, on
every route ([release mask](0006-clang-lld-image-bound-plan-release-mask.md)).

- [`release_strip.rs:20`](../src/userspace/tool_capsules/release_strip.rs#L20 "RELEASE_STRIPPED")
  is the pair; `strip(caps, dev)` (line 25) clears it unless `dev`;
  `start_request` (line 34) is `strip` with
  `cfg!(feature = "nonos-dev-attest")`, built in every kernel
  ([`src/userspace/tool_capsules/mod.rs:49`](../src/userspace/tool_capsules/mod.rs#L49 "release_strip")).
  Where `start_caps.rs` is built, a const assert holds its pair equal
  ([`start_caps.rs:24`](../src/userspace/tool_capsules/start_caps.rs#L24 "RELEASE_STRIPPED")).
- Both spawn requests of the tool tree ask through it: the spawn of a
  registry entry, which `run_named` and the boot run both take
  ([`spec.rs:115`](../src/userspace/tool_capsules/spec.rs#L115 "start_request")),
  and the model fetcher
  ([`src/userspace/tool_capsules/model_fetch/spawn.rs:65`](../src/userspace/tool_capsules/model_fetch/spawn.rs#L65 "start_request")).
  Each MkToolRun bound weighs the same request
  ([`src/userspace/tool_capsules/run.rs:74`](../src/userspace/tool_capsules/run.rs#L74 "start_request")),
  for the fetcher `REQUEST`, which is `start_request(CAPS)`
  ([`src/userspace/tool_capsules/run.rs:60`](../src/userspace/tool_capsules/run.rs#L60 "REQUEST"),
  [`src/userspace/tool_capsules/model_fetch/spawn.rs:40`](../src/userspace/tool_capsules/model_fetch/spawn.rs#L40 "REQUEST")).
  The Linux personality is no tool spec; its install role is a holder kind.
- No release tool needs either bit. No release entry asks one: libc-test
  asks `0x15D` ([`src/userspace/tool_capsules/apps.rs:93`](../src/userspace/tool_capsules/apps.rs#L93 "0x15D")).
  Its release manifest and catalogue row still offer ProcessSpawn, for the
  echo spawn test
  ([`Capsule.mk:24`](../userland/capsule_libc_test/Capsule.mk#L24 "ProcessSpawn")),
  which the install mask takes on release; the kernel asks it only on a
  development kernel
  ([`src/userspace/tool_capsules/dev_tools.rs:105`](../src/userspace/tool_capsules/dev_tools.rs#L105 "configure_embedded")),
  so on release only that test is predicted to fail; not booted.
- `check_tool_start_caps.py` pins the strip, each route, both bounds and
  the assert, and fails each `requested_caps` of the tool tree, in any
  form (field init shorthand, a binding, a space before the colon), that
  is not a field set by `start_request`
  ([`tool_release_strip.py:80`](../scripts/tool_release_strip.py#L80 "strip_problems")),
  as the route test of `strip_tests.rs` does; these are a second line.

## Review

- Does `CAPSULE_DEV_OPTIONAL_CAPS` grant anything by itself on a
  development seal: no. The seal adds the bits to the optional caps and
  the ceiling of the manifest ([`capsules.py:72`](../tools/nonos_seal/capsules.py#L72 "dev_caps"));
  a process holds an optional bit only when its start asks it. The registry
  entry asks both on a development kernel, and the mask takes both from a
  tool the kernel starts
  ([`sign_mask.rs:46`](../src/security/local_build/sign_mask.rs#L46 "cleared")):
  no holder token, and a namespace with a tool tree. A tool a caller
  starts keeps both, and only the Terminal holder is admitted as that
  caller (unit 4a). A start by the signed form carries no token and no
  tool mark, so the mask takes both there too.
- Is the check run on every release path: `release.yml` runs the flake check
  `static-tree`, which is `run-static-checks.sh`; `static-abi` runs both
  again. Neither script reads a feature: both builds are held alike.
