/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The IOVA hole search of the broker picks the first hole that fits**,
on the extracted `first_fit` of
`src/hardware/broker/confine/iova_holes.rs`. A hole is a pair of a
start and an end; `fitsAt l len k`: hole `k` exists, `len` is not zero
and fits between its start and end. `first_fit_spec`: for holes whose
starts are at most their ends (`Wf`), `first_fit` never panics; it
answers the first index that fits, or none when no hole fits.
-/

import NonosExtraction.ModHardwareBrokerConfineIovaHoles.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes

set_option linter.hashCommand false

namespace NonosExtraction.IovaHoles

/-- Every hole starts at or below its end. -/
def Wf (l : List (Std.U64 × Std.U64)) : Prop := ∀ h ∈ l, h.1.val ≤ h.2.val

/-- Hole `k` exists and `len` (nonzero) fits in it. -/
def fitsAt (l : List (Std.U64 × Std.U64)) (len : Nat) (k : Nat) : Prop :=
  ∃ s e, l[k]? = some (s, e) ∧ 0 < len ∧ s.val + len ≤ e.val

/-- What the search knows after looking at the holes below `j`. -/
def Seen (l : List (Std.U64 × Std.U64)) (len : Nat) (j : Nat) : Option Std.Usize → Prop
  | none => ∀ k < j, ¬ fitsAt l len k
  | some i => i.val < j ∧ fitsAt l len i.val ∧ ∀ k < i.val, ¬ fitsAt l len k

theorem first_fit_spec (holes : alloc.vec.Vec (Std.U64 × Std.U64)) (length : Std.U64)
    (hwf : Wf holes.val) :
    hardware.broker.confine.iova_holes.first_fit holes length ⦃ o =>
      Seen holes.val length.val holes.length o ⦄ := by
  unfold hardware.broker.confine.iova_holes.first_fit hardware.broker.confine.iova_holes.first_fit_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Option Std.Usize × Std.Usize) => holes.length - st.2.val)
    (inv := fun (st : Option Std.Usize × Std.Usize) => st.2.val ≤ holes.length ∧
      Seen holes.val length.val st.2.val st.1)
  · rintro ⟨found, j⟩ ⟨hj, hs⟩
    simp only at hj hs
    dsimp only
    unfold hardware.broker.confine.iova_holes.first_fit_loop.body
    step*
    have hjl : j.val < holes.val.length := by scalar_tac
    have hget : holes.val[j.val]? = some (start, end1) := by
      rw [List.getElem?_eq_getElem hjl, start_post]
    have hse : start.val ≤ end1.val := hwf _ (List.mem_of_getElem? hget)
    cases found with
    | some i =>
      obtain ⟨hi, hf, hlt⟩ := hs
      simp only [Option.isNone_some, Bool.false_eq_true, if_false, bind_tc_ok]
      step*
      exact ⟨by scalar_tac, ⟨by scalar_tac, hf, hlt⟩, by scalar_tac⟩
    | none =>
      simp only [Option.isNone_none, if_true]
      split
      · step*
        split
        · step*
          refine ⟨by scalar_tac, ⟨by scalar_tac, ⟨start, end1, hget, by scalar_tac, by scalar_tac⟩, hs⟩,
            by scalar_tac⟩
        · step*
          refine ⟨by scalar_tac, fun k hk => ?_, by scalar_tac⟩
          by_cases hkj : k = j.val
          · subst hkj; rintro ⟨s', e', hk', -, hle⟩
            rw [hget] at hk'; cases hk'; scalar_tac
          · exact hs k (by scalar_tac)
      · step*
        refine ⟨by scalar_tac, fun k _ ⟨_, _, _, hpos, _⟩ => ?_, by scalar_tac⟩
        scalar_tac
  · simp [Seen]

#print axioms first_fit_spec

end NonosExtraction.IovaHoles
