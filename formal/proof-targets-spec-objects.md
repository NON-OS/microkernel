# Proof targets: F4 and F5

The class mask change and the bound on the objects a process makes.

### F4. The class mask of a table changes: specified and refined

`Step.maskSet` and `maskSetPost` are in `formal/Formal/Cap/Spec.lean`; the
premises are a live process, a mask within the ceiling, and a mask that admits
every capability the table holds. `inv_maskSet` shows `Inv` kept, and every
invariant and confinement theorem proved by induction over `Step` (`IpcInv`,
`MemInv`, `SpaceInv`, `BadgeInv`, `SchedInv`, integrity,
`authority_confinement`, `label_confinement`) covers the new step: it changes
no capability, so `Holds` is unchanged. `class_mask_fixed` states that a mask
changes only by this step and only within the ceiling. The refinement of
`core/mask.rs` below is proved: `narrow_spec`
(`verification/extraction/lean/NonosExtraction/CapCoreMaskRefinement.lean`)
and `set_mask_refines` (`CapCoreSetMaskRefinement.lean`), E8 of
`formal/proof-targets.md`.

The specification keeps the mask of a table fixed from the step that makes it.
The kernel changes it whenever the capability word of a process changes
(`core::mask::set_mask`, from `caps::apply` and `install_spawn`):
narrowing deletes every capability of a class the new mask leaves out, each
as `Step.delete` does, then sets the mask; widening only sets it.

- Module: `formal/Formal/Cap/Spec.lean` gains `Step.maskSet`, with
  `maskSetPost s p m` after the deletes; `Inv`, `IpcInv`, `MemInv` and
  `label_confinement` are to be shown preserved.
- Refinement: an extraction entry over `core/mask.rs` showing `set_mask` is
  a sequence of `delete` steps then `maskSet` (or, on a clock that runs out,
  the reparent and removal it falls back to, also as deletes).

```lean
-- | maskSet (s : St) (p : Pid) (m : Mask) :
--     s.maskOf p ≠ none →
--     (∀ h k, s.lookup ⟨p, h⟩ = some k → P.allows m k) →
--     Step P s (maskSetPost s p m)
theorem maskSet_inv {P : Plat} {s : St} {p : Pid} {m : Mask} (I : Inv P s)
    (hp : s.maskOf p ≠ none) (hk : ∀ h k, s.lookup ⟨p, h⟩ = some k → P.allows m k) :
    Inv P (maskSetPost s p m)
```

`Mask`, `P.allows` and `maskSetPost` are to be defined with it, `allows`
reading a capability class off `P.classOf` as `create` does.

### F5. Each process holds a bounded number of the objects it made

`core::quota` (on main with core::make) refuses a make by a process that
already holds its limit of live objects it made, after a sweep: 1024 for a
process whose class mask holds RegisterService, 64 for any other, the mask
being the capability word its signed manifest grants. An object counts
against its maker until it is freed, whoever holds its capabilities.

- Module: `formal/Formal/Cap/Spec.lean` gains `St.made : Pid → Nat` (live
  objects made, by maker) and `limitOf : Mask → Nat`; `Step.create` gains
  the premise `s.made c < limitOf (s.maskOf c)` and adds one to `made c`;
  freeing an object (sweep) takes one off the count of its maker.
- Statement: the bound is an invariant of every reachable state, so no
  process holds more than its limit, and the pool always has room for any
  process below its own limit while the pool is not full.

```lean
-- theorem made_bounded {P} {s} (hr : Reachable P s) (p : Pid) (m : Mask)
--     (hm : s.maskOf p = some m) : s.made p ≤ limitOf m
```

On the extracted code (`verification/extraction/lean/NonosExtraction/CapCoreQuotaRefinement.lean`,
over `core/quota.rs`): `limit_for` returns 1024 or 64; `charge`, `release`
and `forget` are proved as updates of the count and maker tables; `Acc`,
the count of each pid equal to the number of live objects naming it as maker, is
kept by a charge on a free index, a release and a forget; and `make_bounded`
shows a charge that `room` admits leaves its maker at most its limit.

In the model (`formal/Formal/Cap/Quota.lean`): `St.made` and `P.limitOf`;
`create` of an endpoint or notification (`Quota`) needs the creator below the
limit of its mask and adds one; `spawn` and `exit` reset the count of a pid.
`made_bounded` proves no process exceeds the largest limit. The statement
above, bounded by the limit of the *current* mask, does not hold: a mask
change can remove RegisterService from a process holding 1,024 objects.
The kernel checks the limit at each make only, which is `create` premise.
