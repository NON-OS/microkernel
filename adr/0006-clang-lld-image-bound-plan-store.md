# ADR 0006, plan: the start route of a tool program from the store

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only; nothing here is built. Unit 9, trust path, **not ready**.

## Unit 9: the start route of a tool program over `ELF_MAX`

**Not ready.** The route writes the tool mark, `started_by` Caller,
from a `MkCapsuleLoad` through the installer. The accepted
[routes](0006-clang-lld-image-bound-routes.md) page writes it from
`MkToolRun` alone, its row for a `MkCapsuleLoad` from a caller not
rooted reads as today, and the start page grants the consent only to a
tool started through `MkToolRun`. No unit builds this until those pages
are amended, the amendment carries every item of the list below, and the
amendment is reviewed. It also needs the first release of
[ADR 0004](0004-spawn-image-staged-in-frames.md), units C0 to C4: until
it lands the installer refuses the image at 16 MiB
([`artifacts.rs:32`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L32 "MAX_ARTIFACT")),
and the kernel at `ELF_MAX`, both EINVAL. The route as drafted:

1. The dev Terminal asks the installer `load_by_name` for `cc-test`. The
   installer reads `/capsules/cc-test.*` and calls `MkCapsuleLoad` with
   the Terminal as parent, staged in frames by ADR 0004.
2. [`load_capsule_from_vfs`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs#L32 "load_capsule_from_vfs")
   compares the manifest bytes with the entries of a new `store_tools.rs`,
   a table of the kernel under `nonos-dev-attest` that bakes the manifest,
   certificate and trailer of each store tool and no image. A match,
   byte for byte, is the one case the names check of unit 6 admits a
   tool name; any other is EPERM.
3. The verified spawn checks the staged digest against the payload hash
   of that manifest
   ([`manifest.rs:41`](../src/security/capsule_manifest/schema/manifest.rs#L41 "payload_hash"),
   [`src/security/capsule_manifest/verify/payload.rs:32`](../src/security/capsule_manifest/verify/payload.rs#L32 "payload_hash")):
   a mismatch is EACCES. A span over
   [`IMAGE_PAGES_MAX`](../src/elf/loader/core/image_pages.rs#L27 "IMAGE_PAGES_MAX")
   is EACCES as well: the map of `MkCapsuleLoad` answers every spawn
   failure so
   ([`src/syscall/microkernel/capsule_load/errno.rs:64`](../src/syscall/microkernel/capsule_load/errno.rs#L64 "Spawn")).
4. The parent named by the installer has passed `admits` (unit 2, before
   the hold), and `tool_parent::holds` of units 3 and 4a: LocalSign and
   ProcessSpawn itself, installed with the Terminal holder, else EPERM.
   The bound of
   [`check`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L57 "check")
   is no such test: it waives a SpawnWindow parent.
5. Install takes `ToolStart` with `started_by` Caller (unit 3), prints
   one `[TOOL-START]` line for the tool, and queues it.

## What the amendment must carry

- **F3, the parent after the stage.** Step 4 runs after the stage and
  the hash of step 3, against the rule of unit 2 that every check comes
  before any hold or copy: a SpawnWindow parent with neither bit forces a
  stage of up to 256 MiB before it is refused, and gets EACCES in place
  of EPERM. The amendment moves `holds` beside `admits`, on the attested
  parent, before the hold of the load, and its test reads EPERM with no
  frame staged.
- **F5, the caps of a baked store manifest.** For a SpawnWindow parent
  [`missing`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L37 "missing")
  answers 0, so nothing bounds the caps a baked manifest grants, and the
  Terminal holds SpawnWindow
  ([`spawn.rs:51`](../src/userspace/capsule_terminal/spawn.rs#L51 "SpawnWindow")).
  The amendment adds a build-time check and a Kani case that the caps of
  each `store_tools.rs` manifest lie within `SANDBOX_CAPS |
  serial_debug_cap() | tool_start_caps()`, and that each carries the
  signed peer list of unit 1.
- **m5, the start bound to the installer, and one program per name.**
  A direct `MkCapsuleLoad` by any ProcessSpawn holder also matches
  `store_tools.rs`, so the start is not bound to the installer; the
  route skips `runs::record`
  ([`src/userspace/tool_capsules/run.rs:82`](../src/userspace/tool_capsules/run.rs#L82 "record"))
  and the one-at-a-time EEXIST of `MkToolRun`; a registry entry and a
  store tool could both register `tool.cc-test` on one image; and no
  tool tree is defined for clang or ld.lld as store tools. The amendment
  binds the match to a caller holding SpawnBroker, records the run and
  answers EEXIST as `run_named` does, refuses a store entry whose name a
  registry entry of the image holds, and adds a tree to `TOOL_TREES` (and
  a peer list) for each store tool, or keeps clang and ld.lld out.

- Files, kernel (9a): `store_tools.rs` in `src/userspace/tool_capsules/`
  (new), `embed_macro.rs` (a form with no image), `from_vfs/load/spawn.rs`,
  `names.rs`, `capsule_load/handle.rs`, the proofs.
- Files, build (9b): `tools/nonos_preflight/store_groups.py` (a group
  that packs the image of each enabled store tool on a development image
  alone), `tools/nonos_seal/dev_scope.py`, `tools/nix/capsules.nix`, and
  in `tools/nonos_dev_image_tests/` a new case of `test_dev_scope_store.py`.
- Tests that fail on main: `store_tool_tests.rs` (a manifest equal to the
  entry gets `ToolStart`; one byte off, EPERM; a rooted or local parent,
  EPERM; a SpawnWindow parent with neither bit, or a holder other than
  the Terminal, EPERM; with no `nonos-dev-attest` the table is empty, by
  source); the new case of `test_dev_scope_store.py` (the group on a
  development image with the feature, never on a release); guest step
  `run.store`.
- Reverts caught: the match on the namespace alone; the names check
  admitting a tool name with no match; `started_by` Kernel taken for a
  broker load; the group packed on a release; `holds` dropped for the
  waiver of `check`.
- Review: the installer as the reader of a tool image, ADR 0004 already
  binding the parent; a baked manifest pinned per kernel build, so a new
  cc-test needs a new kernel; whether a staged load can carry a
  `ToolStart` past the books of ADR 0004 on a kill.

GUEST JOB: on a development image with `nonos-capsule-cc-test` and the
store group, after units 1 to 9 and ADR 0004 C0 to C4: the dev Terminal
starts cc-test from the store; expected one `[TOOL-START]` line naming
its root, then the steps of `cc-test.steps` as the routes page records.
