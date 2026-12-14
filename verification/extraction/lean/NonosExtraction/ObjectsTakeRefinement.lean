/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`Objects::take` never hands out an id twice** (F-6, F-7), over the
extraction of `src/capabilities/core/objects.rs` with `core::sweep`.
`take_fresh`: from `ObjInv o S`, `take` returns; when it answers an id,
that id is `idOf g i` for a pair `S` does not hold, and `ObjInv` holds
after it with that pair added; when it answers none, `ObjInv` holds.
`release_inv`, `give_back_inv` and `sweep_inv` keep `ObjInv` for the
same pairs, so after any of them `take` still answers only a pair not
handed out before; `idOf_inj` makes distinct pairs distinct ids.
-/

import NonosExtraction.ObjInvTakeListRefinement
import NonosExtraction.ObjectsReleaseRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_objects
open NonosExtraction.ObjList

set_option linter.hashCommand false

namespace NonosExtraction.CapObjects

theorem obits : capabilities.core.ipc.types.OBJ_INDEX_BITS = 16#u32 := by
  unfold capabilities.core.ipc.types.OBJ_INDEX_BITS; rfl

theorem take_fresh (o : capabilities.core.objects.Objects) (S : Nat → Nat → Prop) (kind : Std.U8)
    (I : ObjInv o S) :
    capabilities.core.objects.Objects.take o kind ⦃ r =>
      match r.1 with
      | none => ObjInv r.2 S
      | some id => ∃ g i, id.val = idOf g i ∧ i < 65536 ∧ g < 2 ^ 48 ∧ ¬ S g i ∧
          ObjInv r.2 (fun g' i' => S g' i' ∨ (g' = g ∧ i' = i)) ⦄ := by
  have hg : o.gen.val.length = o.used.val.length := I.glen
  have hk : o.kind.val.length = o.used.val.length := I.klen
  have hr : o.used.val.length ≤ 65536 := I.room
  unfold capabilities.core.objects.Objects.take
  simp only [alloc.vec.Vec.pop]
  rcases hl : o.free.val.getLast? with _ | j
  · have hf : o.free.val = [] := List.getLast?_eq_none_iff.mp hl
    have hnb : 16 < System.Platform.numBits := by
      cases System.Platform.numBits_eq <;> simp [*]
    unfold capabilities.core.objects.OBJECTS
    simp only [bind_tc_ok, obits]
    step*
    · rw [i3_post1]; simp [v3_post, v2_post]; omega
    · rw [i3_post1]; simp [v3_post, v1_post]; omega
    · have hU : index_mut_back = v3.set i3 := ‹_›
      have hK : index_mut_back1 = v2.set i3 := ‹_›
      have hn : i3.val = o.used.val.length := by rw [i3_post1]; simp [v3_post]
      have hi1 : i1.val = 65536 := by
        rw [i1_post1, Nat.shiftLeft_eq]
        simp only [Usize.size, Usize.numBits]
        cases System.Platform.numBits_eq <;> simp [*]
      have hlt : o.used.val.length < 65536 := by
        have := ‹o.used.len < i1›; scalar_tac
      have hi4 : i4.val = 0 := by rw [i4_post]; simp [v1_post, hn, hg]
      have hi5 : i5.val = 0 := by rw [i5_post1, hi4]; simp
      have hi7 : i7.val = o.used.val.length := by
        rw [i7_post1, UScalar.val_or, hi5, i6_post, cast_usize_u64, hn]; simp
      obtain ⟨hS, I'⟩ := inv_new (kind' := (v2.set i3 kind).val) (used' := (v3.set i3 true).val)
        I hlt (by simp [alloc.vec.Vec.set_val_eq, v2_post, hk])
        (by simp [alloc.vec.Vec.set_val_eq, v3_post])
      refine ⟨0, o.used.val.length, by rw [hi7]; simp [idOf], hlt, by norm_num, hS, ?_⟩
      show ObjInvL _ _ _ _ _
      rw [hU, hK, v1_post, hf]; exact I'
    · rw [hf] at *; exact I
  · obtain ⟨ys, hys⟩ := List.getLast?_eq_some_iff.mp hl
    have hj : j.val < o.used.val.length :=
      (List.getElem?_eq_some_iff.mp (I.fr j (by rw [hys]; simp))).1
    simp only [bind_tc_ok, obits]
    step*
    have hU : index_mut_back = o.used.set i1 := ‹_›
    have hK : index_mut_back1 = o.kind.set i1 := ‹_›
    have hi1 : i1.val = j.val := by rw [i1_post, cast_u32_usize]
    have hgj : o.gen.val[j.val]? = some i2 := by
      refine List.getElem?_eq_some_iff.mpr ⟨by omega, ?_⟩
      simp [i2_post, hi1]
    have hb := I.gbound _ _ hgj
    have hi3 : i3.val = i2.val * 65536 := by
      rw [i3_post1, Nat.shiftLeft_eq]; exact Nat.mod_eq_of_lt (by scalar_tac)
    have hi5 : i5.val = i2.val * 65536 + j.val := by
      rw [i5_post1, UScalar.val_or, hi3, i4_post, cast_usize_u64, hi1]
      have := Nat.shiftLeft_add_eq_or_of_lt (i := 16) (b := j.val) (by omega) i2.val
      rw [Nat.shiftLeft_eq] at this; simpa using this.symm
    obtain ⟨hS, I'⟩ := inv_pop (kind' := (o.kind.set i1 kind).val)
      (used' := (o.used.set i1 true).val) I hys hgj
      (by simp [alloc.vec.Vec.set_val_eq]) (by simp [alloc.vec.Vec.set_val_eq])
      (fun q hq => by simp only [alloc.vec.Vec.set_val_eq]; rw [List.getElem?_set_ne (by omega)])
    refine ⟨i2.val, j.val, by rw [hi5]; rfl, by omega, hb, hS, ?_⟩
    show ObjInvL _ _ _ _ _
    rw [hU, hK]; simpa [hys] using I'

#print axioms obits
#print axioms take_fresh

end NonosExtraction.CapObjects
