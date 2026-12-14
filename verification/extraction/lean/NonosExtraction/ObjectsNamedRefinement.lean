/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**What the sweep reads before it frees** (F-6), over the extraction of
`src/capabilities/core/objects.rs` with `core::sweep`. `named_spec`:
`named_objects n tables` returns a vector of length `n`, whatever the
tables hold. `quota_release_ok`: `Quota::release` always returns.
-/

import NonosExtraction.ModCapabilitiesCoreObjects.Funs

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_objects

set_option linter.hashCommand false

namespace NonosExtraction.CapObjects

theorem ix_eq (id : Std.U64) :
    capabilities.core.ipc.types.ix id = ok (UScalar.cast .Usize (id &&& 65535#u64)) := by
  unfold capabilities.core.ipc.types.ix capabilities.core.ipc.types.OBJ_INDEX_BITS
  rfl

theorem imu {α : Type} (v : alloc.vec.Vec α) (i : Std.Usize) (h : i.val < v.val.length) :
    v.index_mut_usize i = ok (v.val[i.val]'h, v.set i) := by
  simp [alloc.vec.Vec.index_mut_usize, alloc.vec.Vec.index_usize, List.getElem?_eq_getElem h]

@[step]
theorem mark_loop_spec (slots : alloc.vec.Vec (Option capabilities.core.types.Cap))
    (named : alloc.vec.Vec Bool) (s : Std.Usize) :
    capabilities.core.sweep.mark_named_loop named slots s ⦃ r =>
      r.val.length = named.val.length ⦄ := by
  unfold capabilities.core.sweep.mark_named_loop
  apply loop.spec_decr_nat
    (measure := fun (st : alloc.vec.Vec Bool × Std.Usize) => slots.val.length - st.2.val)
    (inv := fun (st : alloc.vec.Vec Bool × Std.Usize) => st.1.val.length = named.val.length)
  · rintro ⟨nm, k⟩ hn
    simp only at hn
    unfold capabilities.core.sweep.mark_named_loop.body
    simp only [alloc.vec.Vec.len, alloc.vec.Vec.index_slice_index,
      alloc.vec.Vec.index_mut_slice_index]
    split
    · step*
      cases o <;> simp only [ix_eq, bind_tc_ok] <;> split
      all_goals (try (rw [imu nm _ (by scalar_tac)]; simp only [bind_tc_ok]))
      all_goals step*
    · exact (WP.spec_ok _).mpr hn
  · rfl

theorem named_loop_spec (tables : Slice capabilities.core.types.Table)
    (named : alloc.vec.Vec Bool) (t : Std.Usize) :
    capabilities.core.sweep.named_objects_loop tables named t ⦃ r =>
      r.val.length = named.val.length ⦄ := by
  unfold capabilities.core.sweep.named_objects_loop
  apply loop.spec_decr_nat
    (measure := fun (st : alloc.vec.Vec Bool × Std.Usize) => tables.val.length - st.2.val)
    (inv := fun (st : alloc.vec.Vec Bool × Std.Usize) => st.1.val.length = named.val.length)
  · rintro ⟨nm, k⟩ hn
    simp only at hn
    unfold capabilities.core.sweep.named_objects_loop.body capabilities.core.sweep.mark_named
    step*
  · rfl

@[step]
theorem named_spec (n : Std.Usize) (tables : Slice capabilities.core.types.Table) :
    capabilities.core.sweep.named_objects n tables ⦃ r => r.val.length = n.val ⦄ := by
  unfold capabilities.core.sweep.named_objects
  step*
  step with named_loop_spec
  simp_all

theorem quota_release_ok (q : capabilities.core.quota.Quota) (i : Std.Usize) :
    ∃ q', capabilities.core.quota.Quota.release q i = ok q' := by
  unfold capabilities.core.quota.Quota.release
  simp only [lift, alloc.vec.Vec.deref_mut, core.slice.Slice.get_mut, bind_tc_ok]
  cases h1 : q.maker.val[i.val]? with
  | none => simp [h1]
  | some m =>
    simp [h1, core.mem.replace]
    split <;> exact ⟨_, rfl⟩

#print axioms mark_loop_spec
#print axioms named_loop_spec
#print axioms named_spec
#print axioms quota_release_ok

end NonosExtraction.CapObjects
