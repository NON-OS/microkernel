/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Giving back the top run of IOVA space frees exactly that run**, on the
extracted `give_back` of `src/hardware/broker/confine/iova_holes.rs`.
`give_back_top_spec`: for well-formed holes and a nonzero run that ends
at the bump pointer, `give_back` never panics, keeps a prefix of the
holes, and an address is free afterwards (at or above the new bump
pointer, or in a hole) exactly when it was free before or lies in the
run. `give_back_skip_spec`: a zero length or a run past the top of the
64-bit space leaves everything unchanged.
-/

import NonosExtraction.IovaGiveBackLoopRefinement

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes

set_option linter.hashCommand false

namespace NonosExtraction.IovaHoles

theorem give_back_top_spec (next : Std.U64) (holes : alloc.vec.Vec (Std.U64 × Std.U64))
    (iova length : Std.U64) (hwf : Wf holes.val) (hpos : 0 < length.val)
    (htop : iova.val + length.val = next.val) :
    hardware.broker.confine.iova_holes.give_back next holes iova length ⦃ r =>
      r.2.val <+: holes.val ∧ ∀ a, (r.1.val ≤ a ∨ Cov r.2.val a) ↔
        (next.val ≤ a ∨ Cov holes.val a ∨ (iova.val ≤ a ∧ a < next.val)) ⦄ := by
  have hca : iova.checked_add length = some next := by
    have h1 := U64.checked_add_bv_spec iova length
    revert h1
    cases hc : iova.checked_add length with
    | none => intro h; have : next.val ≤ U64.max := by scalar_tac
              omega
    | some z => rintro ⟨_, hz, _⟩; exact congrArg some (UScalar.eq_of_val_eq (by omega))
  have hne : ¬ iova.val = next.val := by omega
  have e : hardware.broker.confine.iova_holes.give_back next holes iova length =
      hardware.broker.confine.iova_holes.give_back_loop iova holes := by
    unfold hardware.broker.confine.iova_holes.give_back hardware.broker.confine.iova_space.after_give_back
    simp [lift, hca, core.option.Option.filter, hne, hpos,
      hardware.broker.confine.iova_holes.give_back.closure.Insts.CoreOpsFunctionFnOnceTupleSharedU64Bool.call_once]
  rw [e]
  apply WP.spec_mono (give_back_loop_spec iova holes hwf)
  rintro ⟨n, h⟩ ⟨hp, hc⟩
  refine ⟨hp, fun a => (hc a).trans ?_⟩
  constructor
  · rintro (h | h)
    · by_cases hn : next.val ≤ a
      · exact Or.inl hn
      · exact Or.inr (Or.inr ⟨h, by omega⟩)
    · exact Or.inr (Or.inl h)
  · rintro (h | h | h)
    · exact Or.inl (by omega)
    · exact Or.inr h
    · exact Or.inl h.1

theorem give_back_skip_spec (next : Std.U64) (holes : alloc.vec.Vec (Std.U64 × Std.U64))
    (iova length : Std.U64) (h : length.val = 0 ∨ U64.max < iova.val + length.val) :
    hardware.broker.confine.iova_holes.give_back next holes iova length ⦃ r => r = (next, holes) ⦄ := by
  have e : hardware.broker.confine.iova_holes.give_back next holes iova length = ok (next, holes) := by
    unfold hardware.broker.confine.iova_holes.give_back
    have h1 := U64.checked_add_bv_spec iova length
    cases hc : iova.checked_add length with
    | none => simp [lift, core.option.Option.filter]
    | some z =>
      rw [hc] at h1
      have h0 : ¬ 0 < length.val := by omega
      simp [lift, core.option.Option.filter, h0,
        hardware.broker.confine.iova_holes.give_back.closure.Insts.CoreOpsFunctionFnOnceTupleSharedU64Bool.call_once]
  rw [e]; exact (WP.spec_ok _).mpr rfl

#print axioms give_back_top_spec
#print axioms give_back_skip_spec

end NonosExtraction.IovaHoles
