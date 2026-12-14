/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Lowering the bump pointer swallows exactly the holes it reaches**, on
the extracted `give_back` loop of
`src/hardware/broker/confine/iova_holes.rs`. `give_back_loop_spec`: for
well-formed holes the loop never panics, keeps a prefix of the holes, and
the addresses at or above the bump pointer or in a hole are the same
before and after.
-/

import NonosExtraction.HolesDefRefinement
import NonosExtraction.ModHardwareBrokerConfineIovaHoles.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes

set_option linter.hashCommand false

namespace NonosExtraction.IovaHoles

theorem give_back_loop_spec (next : Std.U64) (holes : alloc.vec.Vec (Std.U64 × Std.U64))
    (hwf : Wf holes.val) :
    hardware.broker.confine.iova_holes.give_back_loop next holes ⦃ r =>
      r.2.val <+: holes.val ∧ ∀ a, (r.1.val ≤ a ∨ Cov r.2.val a) ↔ (next.val ≤ a ∨ Cov holes.val a) ⦄ := by
  unfold hardware.broker.confine.iova_holes.give_back_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Std.U64 × alloc.vec.Vec (Std.U64 × Std.U64)) => st.2.val.length)
    (inv := fun (st : Std.U64 × alloc.vec.Vec (Std.U64 × Std.U64)) => st.2.val <+: holes.val ∧
      ∀ a, (st.1.val ≤ a ∨ Cov st.2.val a) ↔ (next.val ≤ a ∨ Cov holes.val a))
  · rintro ⟨n, h⟩ ⟨hp, hc⟩
    simp only at hp hc
    dsimp only
    cases hg : h.val.getLast? with
    | none =>
      have e : hardware.broker.confine.iova_holes.give_back_loop.body n h = ok (.done (n, h)) := by
        unfold hardware.broker.confine.iova_holes.give_back_loop.body
        simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg]
      rw [e]; exact (WP.spec_ok _).mpr ⟨hp, hc⟩
    | some p =>
      obtain ⟨s, top⟩ := p
      by_cases htn : top = n
      · subst htn
        have e : hardware.broker.confine.iova_holes.give_back_loop.body top h =
            ok (.cont (s, ⟨h.val.dropLast, by have := h.property; simp only [List.length_dropLast]; omega⟩)) := by
          unfold hardware.broker.confine.iova_holes.give_back_loop.body
          simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg, alloc.vec.Vec.pop]
        rw [e]
        have hsn : s.val ≤ top.val :=
          hwf (s, top) (hp.subset (List.mem_of_getLast? hg))
        refine (WP.spec_ok _).mpr ⟨⟨(List.dropLast_prefix _).trans hp, fun a => ?_⟩, ?_⟩
        · exact (cov_pop _ s top hg hsn a).trans (hc a)
        · have : h.val ≠ [] := by intro he; simp [he] at hg
          simp only [List.length_dropLast]
          have := List.length_pos_of_ne_nil this
          omega
      · have e : hardware.broker.confine.iova_holes.give_back_loop.body n h = ok (.done (n, h)) := by
          unfold hardware.broker.confine.iova_holes.give_back_loop.body
          have hv : top.val ≠ n.val := fun hv => htn (UScalar.eq_of_val_eq hv)
          simp [core.slice.Slice.last, alloc.vec.Vec.deref, hg, hv]
        rw [e]; exact (WP.spec_ok _).mpr ⟨hp, hc⟩
  · exact ⟨List.prefix_refl _, fun _ => Iff.rfl⟩

#print axioms give_back_loop_spec

end NonosExtraction.IovaHoles
