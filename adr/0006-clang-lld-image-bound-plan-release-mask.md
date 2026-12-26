# ADR 0006, plan: the release strip of the install mask

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. It
amends the [mask](0006-clang-lld-image-bound-plan-mask.md) of unit 4b and
closes what the release strip of unit 5
([entry](0006-clang-lld-image-bound-plan-entry.md)) left open, trust path,
built in the files this page cites by line. Built is not booted: every
answer below is a host test or a prediction.

## What a release tool could still hold

The release manifest of libc-test offers ProcessSpawn, bit 44, as an
optional cap
([`Capsule.mk:26`](../userland/capsule_libc_test/Capsule.mk#L26 "CAPSULE_OPTIONAL_CAPS")),
and so does its row of `tools/nix/capsules.json`. The strip of a tool start
forms only the requests of the tool tree, so two routes gave the bit on a
release kernel:

- `MkCapsuleLoad`: the request goes to
  [`load_capsule_from_vfs`](../src/syscall/microkernel/capsule_load/handle.rs#L84 "load_capsule_from_vfs"),
  held to the manifest
  ([`named.rs:44`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/named.rs#L44 "within_manifest"))
  and asked as given
  ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs:67`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs#L67 "requested_caps")),
  never through `start_request`; the mask cleared only LocalSign from a
  tool namespace with no tool tree.
- A start by a caller: the envelope is the required and optional caps under
  the ceiling
  ([`preflight.rs:78`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L78 "envelope")),
  so it kept bit 44, and the mask cleared nothing for a Caller start; the
  bound and the declared word held ProcessSpawn, and
  [`sys_cap_grant`](../src/syscall/microkernel/capability/handlers.rs#L36 "sys_cap_grant"),
  through
  [`grant_decision`](../src/syscall/microkernel/capability/grant_rule.rs#L40 "grant_decision"),
  let an Admin holder of ProcessSpawn grant it.

## The strip in the mask

- [`cleared`](../src/security/local_build/sign_mask.rs#L46 "cleared")
  answers, for a tool namespace, what a tool start may not ask in this
  build: `!start_request(u64::MAX)`
  ([`sign_mask.rs:53`](../src/security/local_build/sign_mask.rs#L53 "start_request")),
  the pair of
  [`release_strip.rs:20`](../src/userspace/tool_capsules/release_strip.rs#L20 "RELEASE_STRIPPED")
  without nonos-dev-attest and nothing with it. The pair and the cfg each
  have one definition, there
  ([`release_strip.rs:34`](../src/userspace/tool_capsules/release_strip.rs#L34 "start_request")).
- It is answered for a Caller start too
  ([`sign_mask.rs:55`](../src/security/local_build/sign_mask.rs#L55 "return release")),
  beside the bits of unit 4b
  ([`sign_mask.rs:59`](../src/security/local_build/sign_mask.rs#L59 "sign | spawn | release")),
  with a tool tree or none.
- `words` strikes it from the caps and the envelope
  ([`sign_mask.rs:90`](../src/security/local_build/sign_mask.rs#L90 "caps & !clear"),
  [`sign_mask.rs:91`](../src/security/local_build/sign_mask.rs#L91 "envelope & !clear")),
  so no installed, bound or declared word holds it and no grant gives it
  back. Every install path asks `cleared`
  ([`install_caps.rs:56`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L56 "cleared")):
  `MkCapsuleLoad`, a copy, a registry entry and the model fetcher alike.
  A release run of libc-test now writes `[CAP-DENY] install: pid=P loses
  ProcessSpawn`.
- With nonos-dev-attest the mask is that of unit 4b, unchanged. Its
  module is `pub(crate)` for it
  ([`src/userspace/tool_capsules/mod.rs:49`](../src/userspace/tool_capsules/mod.rs#L49 "release_strip")).
  kernel_proofs mounts the file once, at its kernel path, under
  `userspace/tool_capsules.rs`, for the mask and the strip tests.

## No release tool needs either bit

Release entries ask the sandbox set or `0x15D`, libc-test the second
([`apps.rs:85`](../src/userspace/tool_capsules/apps.rs#L85 "0x15D"));
the kernel asks bit 44 for libc-test only on a development kernel
([`src/userspace/tool_capsules/dev_tools.rs:105`](../src/userspace/tool_capsules/dev_tools.rs#L105 "configure_embedded")),
for its echo spawn test, which alone is predicted to fail on release, as
the entry page says. Its release manifest still offers bit 44, and the
install mask takes it on release. `check_tool_start_caps.py` lists each
release row of a tool namespace that offers bit 33 or 44, today libc-test
with bit 44, and fails when a pin of the strip of the mask is gone
([`tool_release_mask.py:46`](../scripts/tool_release_mask.py#L46 "mask_problems")).

## The text checks are a second line

The kernel strips at install on every route, so `check_tool_start_caps.py`
and `cap_audit_local_sign.py` are a second line. Two rules are added: the
value of a `requested_caps` field is exactly the `start_request` call with
nothing after it
([`tool_release_strip.py:54`](../scripts/tool_release_strip.py#L54 "CALLED")),
and no literal of the tool tree takes fields by a struct update, `..base`
([`tool_release_strip.py:55`](../scripts/tool_release_strip.py#L55 "UPDATE")).
Known limits, not chased: a helper outside the tool tree that widens the
spec it is handed; a bit built at run time, as `1u64.rotate_left(44)`; a
const or macro from outside the tree; and any Rust the readers do not
parse as the compiler does. Each reaches the start request alone: the
install mask still takes the pair.

## Files, tests and reverts

- Kernel: `sign_mask.rs`; `mod.rs` and the comment of `release_strip.rs`
  in `src/userspace/tool_capsules/`.
- Proofs, `userland/kernel_proofs`: `userspace/tool_capsules.rs` (new),
  `userspace.rs`, `dev_serial/mod.rs` and `strip_tests.rs`,
  `process/local_build/release_mask_tests.rs` (new) and `mask_tests.rs`,
  the Kani harness `mask_harness.rs`, `Cargo.toml`.
- Scripts: `tool_release_mask.py` (new), `tool_release_strip.py`,
  `check_tool_start_caps.py`, `tool_entries.py`, `tool_start_caps_plants.py`.
- Lanes: kernel_proofs gains a `nonos-dev-attest` lane, `tools/nix/test-lanes.json`.
- `release_mask_tests.rs`: the pair of the mask is that of the strip; on
  release, for every holder, starter and tree, a tool namespace loses both
  bits from the caps, bound and declared word, both are taken and no grant
  gives one, and any other namespace is masked as by unit 4b; libc-test,
  by a caller start or by `MkCapsuleLoad`, holds no ProcessSpawn; on a
  development kernel every mask is that of unit 4b. `mask_tests.rs` reads
  the release term. Run with and without nonos-dev-attest.
- Reverts, each caught: ProcessSpawn dropped from the mask fails two
  release tests, one of `mask_tests.rs` and the check; the strip applied to
  the caps, not the envelope, two release tests and two of `mask_tests.rs`;
  the strip only with a tool tree, two release tests, one of `mask_tests.rs`
  and the check; the cfg flipped, three tests plain, two with the feature,
  and the check.

## Open

- Moving ProcessSpawn of libc-test from `CAPSULE_OPTIONAL_CAPS` to
  `CAPSULE_DEV_OPTIONAL_CAPS` changes a signed manifest and its row: the
  owner reseals. Not booted; the Kani harness is not run here.
