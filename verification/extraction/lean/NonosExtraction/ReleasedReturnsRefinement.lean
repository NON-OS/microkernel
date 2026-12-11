/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The pieces of the wake list return.** `notice::released`
(src/capabilities/core/notice.rs) runs `outcome::stirred` and
`stir_notes`, which call `Waits::unlist` (src/capabilities/core/waits.rs)
and `named`. `unlist_ok`: `unlist` returns on every record and keeps the
length of `via`; `stirred_ok`: `stirred` returns at most one thread per
`actor` entry; `named_ok`: `named` returns for every table and slot.
-/
import NonosExtraction.CapCoreMemberRefinement
import NonosExtraction.CapCoreAbandonRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.Released
open NonosExtraction.CapCoreView

/-- The `retain` in `unlist`, with the closure `|&w| w != tid`, returns. -/
theorem retain_ok (tid : Std.U32) : ∀ l : List Std.U32, ∃ r, _root_.retainList
    capabilities.core.waits.Waits.unlist.closure.Insts.CoreOpsFunctionFnMutTupleSharedU32Bool l tid = ok r
  | [] => ⟨[], by simp [_root_.retainList]⟩
  | x :: xs => by
    obtain ⟨r, hr⟩ := retain_ok tid xs
    simp only [_root_.retainList,
      capabilities.core.waits.Waits.unlist.closure.Insts.CoreOpsFunctionFnMutTupleSharedU32Bool.call_mut,
      bind_tc_ok, hr]
    split <;> exact ⟨_, rfl⟩

theorem vretain_ok (tid : Std.U32) (n : alloc.vec.Vec Std.U32) : ∃ r, alloc.vec.Vec.retain Global
    capabilities.core.waits.Waits.unlist.closure.Insts.CoreOpsFunctionFnMutTupleSharedU32Bool n tid = ok r := by
  obtain ⟨r, hr⟩ := retain_ok tid n.val
  unfold alloc.vec.Vec.retain
  split <;> rename_i e <;> rw [hr] at e <;> cases e
  exact ⟨_, rfl⟩

/-- `unlist` returns, keeps the length of `via`, and leaves `actor` as it was. -/
theorem unlist_ok (w : capabilities.core.waits.Waits) (tid : Std.U32) :
    ∃ w', capabilities.core.waits.Waits.unlist w tid = ok w' ∧
      w'.via.length = w.via.length ∧ w'.actor = w.actor := by
  unfold capabilities.core.waits.Waits.unlist
  simp only [lift, bind_tc_ok]
  split
  · exact ⟨w, rfl, rfl, rfl⟩
  · rename_i hge
    have hi : (UScalar.cast UScalarTy.Usize tid).val < w.via.length := by
      simp only [ge_iff_le, not_le] at hge; scalar_tac
    simp only [alloc.vec.Vec.index_mut_slice_index, imu_val _ _ hi, bind_tc_ok,
      core.option.Option.take, alloc.vec.Vec.deref_mut, core.slice.Slice.get_mut,
      core.slice.index.Usize.get_mut, Slice.getElem?_Usize_eq]
    rcases hv : w.via.val[(UScalar.cast UScalarTy.Usize tid).val] with _ | ⟨i3, a, b⟩
    · simp
    · rcases hn : w.note.val[i3.val]? with _ | n
      · simp [hn]
      · obtain ⟨r, hr⟩ := vretain_ok tid n
        simp [hn, hr]

/-- `stirred` returns, with at most one thread for each `actor` entry. -/
theorem stirred_ok (h : Held) :
    capabilities.core.outcome.stirred h ⦃ out => out.length ≤ h.waits.actor.length ⦄ := by
  unfold capabilities.core.outcome.stirred capabilities.core.outcome.stirred_loop
  apply loop.spec_decr_nat
    (measure := fun (s : Held × alloc.vec.Vec Std.U32 × Std.Usize) =>
      h.waits.actor.length + 1 - s.2.2.val)
    (inv := fun s => s.1 = h ∧ s.2.1.length ≤ s.2.2.val ∧ s.2.2.val ≤ h.waits.actor.length)
  · rintro ⟨h1, out1, t1⟩ ⟨rfl, hl, ht⟩
    simp only at hl ht
    unfold capabilities.core.outcome.stirred_loop.body
    step*
    all_goals (repeat' split) <;> step*
    all_goals (try (rename_i x _ _; cases x)) <;> step*
    all_goals
      refine ⟨?_, ?_, ?_⟩ <;>
        simp_all only [alloc.vec.Vec.length, List.length_append, List.length_singleton] <;>
        scalar_tac
  · simp

/-- `named` returns, for every table and slot. -/
theorem named_ok (h : Held) (g n : Std.U32) : ∃ o, capabilities.core.notice.named h g n = ok o := by
  unfold capabilities.core.notice.named
  simp only [lift, bind_tc_ok, alloc.vec.Vec.deref, core.slice.Slice.get, core.slice.index.Usize.get,
    core.option.Option.Insts.CoreOpsTry_traitTry.branch]
  rcases h.tables.val[(UScalar.cast UScalarTy.Usize g).val]? with _ | tb
  · simp [core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual]
  · simp only [bind_tc_ok, Slice.getElem?_Usize_eq]
    rcases tb.slots.val[(UScalar.cast UScalarTy.Usize n).val]? with _ | k
    · simp [core.option.OptionShared0T.copied, core.option.OptionOption.flatten, core.option.Option.map]
    · rcases k with _ | k <;>
        simp [core.option.OptionShared0T.copied, core.option.OptionOption.flatten, core.option.Option.map,
          capabilities.core.notice.named.closure.Insts.CoreOpsFunctionFnOnceTupleCapU64.call_once]

end NonosExtraction.Released

#print axioms NonosExtraction.Released.retain_ok
#print axioms NonosExtraction.Released.vretain_ok
#print axioms NonosExtraction.Released.unlist_ok
#print axioms NonosExtraction.Released.stirred_ok
#print axioms NonosExtraction.Released.named_ok
