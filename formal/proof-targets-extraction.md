# Proof targets: extraction E1 to E4

The first extraction targets, proved on the Lean code extracted from the kernel.

## Extraction (verification/extraction/lean)

### E1. The ACPI owner gate: proved

`NonosExtraction/AcpiOwnerOnlyRefinement.lean`, `owner_only_is_membership`,
over the module_crate extraction of `owner_gate.rs`, whose `Iter::any` is the
shared definition. Axioms: propext, Classical.choice, Quot.sound.

### E2. Surface slices cover the range exactly: proved

`NonosExtraction/SurfaceCapSlicesRefinement.lean`, over
`ModSyscallDispatchRouterSurfaceHandlersCap`. `cap::slices` maps a closure
over `0..div_ceil(len, max)`; the surface handlers validate a surface one
usercopy range at a time through it. `slice_spec`: on the extracted closure,
for `i * max < len` and `base + len < 2^64`, the call never fails and returns
`(base + i * max, min(len - i * max, max))`. `count_spec`: the extracted
`div_ceil` is `⌈len / max⌉`. `slices_tile`: for `i < ⌈len / max⌉` each slice
is non-empty and at most `max` long, each ends where the next begins, the
first begins at `base`, and the lengths sum to `len`. `Range::map` is opaque
in the extraction, so that the iterator yields the values of the closure for
`0..n` in order is its documented semantics, a premise of the composition.
Axioms: propext, Classical.choice, Quot.sound.

### E3. Usable RAM runs: proved

`NonosExtraction/UsableRunsRefinement.lean`: `touches_is_overlap` and
`covers_is_containment`, for a table of at most 128 runs. Axioms: propext,
Classical.choice, Quot.sound. `add_len` and `adds_len`
(`UsableRunsAddRefinement.lean`): `add` keeps the length within 128, so every
table built by `add` from `EMPTY` meets that bound.

### E4. Revoke refines the specification: proved

- Module: `NonosExtraction/CapCoreRevokeRefinement.lean` over
  `ModCapabilitiesCoreStep`, read through the cell and index views of
  `CapCoreViewRefinement.lean`.
- Proved: `revoke_refines_all`, Revoke table step refines
  `Formal.Cap.Step.revoke` over a well-formed derivation index (`IdxOk`),
  and on every outcome, `IndexBroken` included, empties only the revoked
  the derivations of the slot (`revoke_step`, `revoke_safe`). `step_exact`
  (`CapCoreRunRefinement.lean`) gives the specification step of every call with
  its post-state named, `Formal.Cap.cancelled` for the three calls that can
  empty a slot. `cancel_gone_abs` (`CapCoreCancelAbsRefinement.lean`) proves
  that the kernel `cancel_gone`, which `life::run` runs after Delete, Move
  and Revoke, performs `Formal.Cap.cancelled`, for an IPC state whose
  blocked threads act on a table index.
- `run_refines` (`CapCoreLifeRunRefinement.lean`) composes the two through
  `life::run`: from a `Good` state, under the IPC premises of
  `cancel_gone_abs` over the state before the call, a call that returns `Ok`
  is one `Formal.Cap.Step` of `absI`, the IPC state included, and a refused
  call leaves `Held` as it was. Axioms: propext, Classical.choice and
  Quot.sound; `Held` holds no opaque library type.
- Caller: none in the image. The capability core is the target object
  model; the running `sys_cap_revoke` clears a mask of capability bits, and
  its rule is proved in `formal/Formal/Proofs/Revoke.lean`.
- IPC state is per thread (`Formal.Cap.Ipc.space`, the table a thread acts
  on): `hrun` names a running thread acting on `c` table, as every table
  step `Acts` does.

```lean
theorem revoke_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hd : Std.U32)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (hrun : ∃ u, base.ipc.th u = .running ∧ base.ipc.space u = c.val)
    (hinv : Formal.Cap.Inv P (abs kd base t clock))
    (hipc : Formal.Cap.cancelGone (abs kd base t' clock') base.ipc = base.ipc)
    (hstep : capabilities.core.step.step t clock c (.Revoke hd) = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs kd base t clock) (abs kd base t' clock')) ∧
    (r ≠ .Ok () → t' = t ∧ clock' = clock)
```
