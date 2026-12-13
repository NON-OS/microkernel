# ADR 0006, plan: the registry entry of the tools and its checks

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
5, trust path, built in the files this page cites by line; its files,
tests and reverts are on the
[entry tests](0006-clang-lld-image-bound-plan-entry-tests.md) page. Built
is not booted: every answer below is a host test or a prediction.

## Unit 5: the registry entry and its checks

- The entries of cc-test and rustc-test
  ([`lang_tests.rs:98`](../src/userspace/tool_capsules/lang_tests.rs#L98 "SANDBOX_CAPS"),
  [`lang_tests.rs:109`](../src/userspace/tool_capsules/lang_tests.rs#L109 "SANDBOX_CAPS"))
  are `SANDBOX_CAPS | serial_debug_cap() | tool_start_caps()`, with
  [`tool_start_caps`](../src/userspace/tool_capsules/start_caps.rs#L17 "tool_start_caps")
  LocalSign and ProcessSpawn under `cfg!(feature = "nonos-dev-attest")` and
  0 otherwise. It lives in `start_caps.rs`, not `spec.rs` as first
  planned: `spec.rs` is at 124 lines. Its module is held to
  `nonos-dev-attest` with one of the two tool features
  ([`mod.rs:54`](../src/userspace/tool_capsules/mod.rs#L54 "start_caps")),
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
  either bit in a release field of the two `Capsule.mk` files, read as
  make reads them, or of `capsules.json`.
  `scripts/cap_audit_local_sign.py`, beside `scripts/cap_audit.py`, lists
  the holders of LocalSign: the three holder kinds, each with its spawn
  site and `Capsule.mk`, and the two registered tools; it fails on one
  more, and on one gone, in a `Capsule.mk`, `capsules.json`,
  `capsules-dev.json` or a file of `src/` that names the bit by the
  variant, the const `LOCAL_SIGN` or a shift by 33. Both run with their self-tests, the plants of
  `tool_start_caps_plants.py` and `cap_audit_local_sign_plants.py`, in
  `nonos-ci/run-static-checks.sh`
  ([`run-static-checks.sh:5290`](../nonos-ci/run-static-checks.sh#L5290 "check_tool_start_caps"))
  and in the flake check `static-abi`
  ([`checks.nix:381`](../tools/nix/checks.nix#L381 "check_tool_start_caps")).
- `test_cc_test_unregistered.py`, booted, a guest job: on a development
  image built without `nonos-capsule-cc-test`, the Terminal starts a
  dev-sealed cc-test by the signed form; it holds neither bit 33 nor bit
  44, and `MkLocalSign`, outside its declared word, ends it with SIGSYS,
  status 159 ([`dispatch.rs:61`](../src/syscall/contract/dispatch.rs#L61 "end_if_undeclared")).
  Unit 6 changes its start to EPERM
  (amendment A5).

## Review

- Does `CAPSULE_DEV_OPTIONAL_CAPS` grant anything by itself on a
  development seal: no. The seal adds the bits to the optional caps and
  the ceiling of the manifest
  ([`capsules.py:72`](../tools/nonos_seal/capsules.py#L72 "dev_caps"));
  a process holds an optional bit only when its start asks it. The
  registry entry asks both on a development kernel, and the mask takes
  both from a tool the kernel starts
  ([`sign_mask.rs:42`](../src/security/local_build/sign_mask.rs#L42 "cleared")):
  no holder token, and a namespace with a tool tree. A tool a caller
  starts keeps both, and only the Terminal holder is admitted as that
  caller (unit 4a). A start by the signed form carries no token and no
  tool mark, so the mask takes both there too.
- Is the check run on every release path: `release.yml` runs the flake
  check `static-tree`, which is `run-static-checks.sh`; `static-abi`
  runs both again. Neither script reads a feature, so a release build and
  a development build are held alike.
