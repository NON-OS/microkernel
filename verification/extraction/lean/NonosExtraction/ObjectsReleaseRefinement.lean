/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`Objects::release` and `Objects::give_back` keep `ObjInv`** (F-6),
over the extraction of `src/capabilities/core/objects.rs`. `ObjInv o S`
is `ObjInvL` on the vectors of `o`. `release_inv`: from `ObjInv o S`,
`release o i` returns, `ObjInv` holds after it for the same pairs, the
index `i` is unused after it, and every other index keeps its use.
`give_back_inv`: the same for the index of an id, `id mod 2^16`.
-/

import NonosExtraction.ModCapabilitiesCoreObjects.Funs
import NonosExtraction.ObjInvListRefinement

open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_objects
open NonosExtraction.ObjList

set_option linter.hashCommand false

namespace NonosExtraction.CapObjects

/-- The allocator invariant of this extraction. -/
def ObjInv (o : capabilities.core.objects.Objects) (S : Nat → Nat → Prop) : Prop :=
  ObjInvL o.gen.val o.kind.val o.used.val o.free.val S

/-- What `release` leaves of the use of each index. -/
def Freed (o o' : capabilities.core.objects.Objects) (i : Nat) : Prop :=
  o'.used.val.length = o.used.val.length ∧
  (∀ j, j ≠ i → o'.used.val[j]? = o.used.val[j]?) ∧
  (i < o.used.val.length → o'.used.val[i]? = some false)

theorem release_inv (o : capabilities.core.objects.Objects) (S : Nat → Nat → Prop)
    (i : Std.Usize) (I : ObjInv o S) :
    ∃ o', capabilities.core.objects.Objects.release o i = ok o' ∧
      ObjInv o' S ∧ Freed o o' i.val := by
  have hgl : o.gen.val.length = o.used.val.length := I.glen
  unfold capabilities.core.objects.Objects.release
  simp only [alloc.vec.Vec.len, alloc.vec.Vec.index_slice_index,
    alloc.vec.Vec.index_mut_slice_index]
  by_cases hge : o.used.val.length ≤ i.val
  · simp only [show i ≥ o.used.len from by scalar_tac, if_true]
    exact ⟨o, rfl, I, rfl, fun _ _ => rfl, fun h => by omega⟩
  · simp only [show ¬ (i ≥ o.used.len) from by scalar_tac, if_false]
    have hi : i.val < o.used.val.length := by omega
    have hig : i.val < o.gen.val.length := by omega
    have iu : ∀ {α : Type} (v : alloc.vec.Vec α) (h : i.val < v.val.length),
        v.index_usize i = ok (v.val[i.val]'h) := by
      intro α v h; simp [alloc.vec.Vec.index_usize, List.getElem?_eq_getElem h]
    have imu : ∀ {α : Type} (v : alloc.vec.Vec α) (h : i.val < v.val.length),
        v.index_mut_usize i = ok (v.val[i.val]'h, v.set i) := by
      intro α v h; unfold alloc.vec.Vec.index_mut_usize; rw [iu v h]
    have hlg : capabilities.core.objects.LAST_GEN = ok 281474976710655#u64 := by
      unfold capabilities.core.objects.LAST_GEN capabilities.core.ipc.types.OBJ_INDEX_BITS
      rfl
    have hu : o.used.val[i.val]? = some (o.used.val[i.val]'hi) := List.getElem?_eq_getElem hi
    have hg : o.gen.val[i.val]? = some (o.gen.val[i.val]'hig) := List.getElem?_eq_getElem hig
    rw [iu o.used hi]
    simp only [bind_tc_ok]
    cases hb : o.used.val[i.val]'hi
    · simp only [Bool.false_eq_true, if_false]
      refine ⟨o, rfl, I, rfl, fun _ _ => rfl, fun _ => by rw [hu, hb]⟩
    · rw [hb] at hu
      simp only [if_true, imu o.used hi, iu o.gen hig, hlg, bind_tc_ok]
      have fr : Freed o { o with used := o.used.set i false } i.val :=
        ⟨by simp, fun j hj => by simp [List.getElem?_set_ne (Ne.symm hj)],
         fun _ => by simp [List.getElem?_set_self hi]⟩
      by_cases hlt : (o.gen.val[i.val]'hig).val < 281474976710655
      · have hl : (o.gen.val[i.val]'hig) < 281474976710655#u64 := by scalar_tac
        simp only [hl, if_true, imu o.gen hig]
        have hr := I.room
        have hfl := free_len I
        obtain ⟨y, hy, hyv⟩ := WP.spec_imp_exists
          (UScalar.add_spec (x := o.gen.val[i.val]'hig) (y := 1#u64) (by scalar_tac))
        have hc : (UScalar.cast UScalarTy.U32 i).val = i.val := by
          rw [UScalar.cast_val_mod_pow_of_inBounds_eq _ _ (by
            simp only [UScalarTy.numBits]; omega)]
        obtain ⟨v, hv, hvv⟩ := WP.spec_imp_exists
          (alloc.vec.Vec.push_spec o.free (UScalar.cast UScalarTy.U32 i) (by scalar_tac))
        simp only [bind_tc_ok, lift, hv]
        refine ⟨{ o with gen := o.gen.set i y, used := o.used.set i false, free := v },
          by simp [hy], ?_, by simpa using fr⟩
        show ObjInvL _ _ _ _ S
        simp only [alloc.vec.Vec.set_val_eq, hvv]
        exact inv_free I hu hg (by simp at hyv; omega) (by simp at hyv; omega) hc
      · have hl : ¬ (o.gen.val[i.val]'hig) < 281474976710655#u64 := by scalar_tac
        simp only [hl, if_false]
        exact ⟨_, rfl, inv_retire I hu, fr⟩

theorem give_back_inv (o : capabilities.core.objects.Objects) (S : Nat → Nat → Prop)
    (id : Std.U64) (I : ObjInv o S) :
    ∃ o', capabilities.core.objects.Objects.give_back o id = ok o' ∧
      ObjInv o' S ∧ Freed o o' (id.val % 65536) := by
  have ha : (id &&& 65535#u64).val = id.val % 65536 := by
    rw [UScalar.val_and, show (65535#u64).val = 2 ^ 16 - 1 from rfl,
      Nat.and_two_pow_sub_one_eq_mod]
  have hc : (UScalar.cast .Usize (id &&& 65535#u64)).val = id.val % 65536 := by
    rw [UScalar.cast_val_mod_pow_of_inBounds_eq _ _ (by
      rw [ha]; simp only [UScalarTy.numBits]
      cases System.Platform.numBits_eq <;> simp [*] <;> omega), ha]
  have hix : capabilities.core.ipc.types.ix id = ok (UScalar.cast .Usize (id &&& 65535#u64)) := by
    unfold capabilities.core.ipc.types.ix capabilities.core.ipc.types.OBJ_INDEX_BITS
    rfl
  obtain ⟨o', h, I', fr⟩ := release_inv o S _ I
  refine ⟨o', ?_, I', by rw [← hc]; exact fr⟩
  unfold capabilities.core.objects.Objects.give_back
  rw [hix]; exact h

#print axioms release_inv
#print axioms give_back_inv

end NonosExtraction.CapObjects
