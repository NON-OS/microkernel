# ADR 0006, plan: the registry entry of the tools and its checks

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only; nothing here is built. Unit 5, trust path.

## Unit 5: the registry entry and its checks

- The entries of cc-test and rustc-test
  ([`lang_tests.rs:93`](../src/userspace/tool_capsules/lang_tests.rs#L93 "SANDBOX_CAPS"),
  [`lang_tests.rs:104`](../src/userspace/tool_capsules/lang_tests.rs#L104 "SANDBOX_CAPS"))
  become `SANDBOX_CAPS | serial_debug_cap() | tool_start_caps()`, with
  `tool_start_caps` LocalSign and ProcessSpawn under
  `cfg!(feature = "nonos-dev-attest")` and 0 otherwise. The two bits join
  `CAPSULE_DEV_OPTIONAL_CAPS` of both `Capsule.mk` files, never the
  release catalogue, as `scripts/check_thread_redirect_cap.py` holds
  another bit.
- `check_tool_start_caps.py`, new under `scripts/`, fails on an entry under
  `src/userspace/tool_capsules/` that reaches either bit outside a
  `nonos-dev-attest` gate, with a planted entry as its self-test, run in
  release CI. `cap_audit_local_sign.py`, new beside `scripts/cap_audit.py`, lists the holders of
  LocalSign, the three holder kinds and the two registered tools, and
  fails on one more.
- Files: `lang_tests.rs`, `spec.rs`, the two `Capsule.mk`, the two
  scripts, the CI list that runs them, and in `tools/nonos_dev_image_tests/`
  `test_cc_test_dev_caps.py` and `test_cc_test_unregistered.py` (new).
- Tests that fail on main: the planted entry; the holder list;
  `test_cc_test_dev_caps.py` (the bits only under `nonos-dev-attest`);
  `test_cc_test_unregistered.py`, booted, a guest job: on a development
  image built without `nonos-capsule-cc-test`, the Terminal starts a
  dev-sealed cc-test by the signed form; it holds neither bit 33 nor bit
  44, and `MkLocalSign`, outside its declared word, ends it with SIGSYS,
  status 159 ([`dispatch.rs:61`](../src/syscall/contract/dispatch.rs#L61 "end_if_undeclared")).
  Unit 6 changes its start to EPERM
  (amendment A5).
- Reverts caught: `tool_start_caps` with no gate; a holder of LocalSign
  past the list; the bits in the required caps of a manifest.
- Review: does `CAPSULE_DEV_OPTIONAL_CAPS` grant anything by itself on a
  development seal; is the check run on every release path.
