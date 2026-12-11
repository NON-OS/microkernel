/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**The premises of `view_out` are kept by every step.** `mapsep_step`: with
`D` separated, an address space a member holds maps only memory objects of
`D` after any step: a mapping there before the step stays one of `D`
(`own_step`), and a new one is made by a holder of both the address space
and the memory object (`maps_from`), a member. `owned_step`: every pid of
`D` still acts on the table of a member after a step by a member, or by any
process that takes no free pid of `D`.
-/

import Formal.Cap.Seen

namespace Formal.Cap

open St

/-- A mapping after a step was there before, or its maker held both ends. -/
theorem maps_from {P : Plat} {s s' : St} (st : Step P s s') {a va : Nat} {e : MapEnt}
    (hm : s'.mem.maps a va = some e) :
    s.mem.maps a va = some e ∨ ∃ c, Holds s c a ∧ Holds s c e.mo := by
  cases st with
  | asMap c ha ka hm0 km va0 i f w _ h1 _ _ h2 =>
    by_cases e1 : a = ka.obj ∧ va = va0
    · obtain ⟨e1, e2⟩ := e1
      subst e1 e2
      have : e = ⟨km.obj, i, f, w⟩ := by simpa [asMapPost, St.tick, setF_apply] using hm.symm
      subst this
      exact Or.inr ⟨c, ⟨ha, ka, h1, rfl⟩, ⟨hm0, km, h2, rfl⟩⟩
    · refine Or.inl ?_
      by_cases e2 : a = ka.obj
      · have e3 : va ≠ va0 := fun h => e1 ⟨e2, h⟩
        subst e2; simpa [asMapPost, St.tick, setF_apply, e3] using hm
      · simpa [asMapPost, St.tick, setF_apply, e2] using hm
  | asUnmap c ha ka va0 =>
    refine Or.inl ?_
    by_cases e2 : a = ka.obj
    · subst e2
      by_cases e3 : va = va0
      · subst e3; simp [asUnmapPost, St.tick, setF_apply] at hm
      · simpa [asUnmapPost, St.tick, setF_apply, e3] using hm
    · simpa [asUnmapPost, St.tick, setF_apply, e2] using hm
  | memSeal c hm0 km =>
    refine Or.inl ?_
    simp only [sealPost, St.tick] at hm
    cases h0 : s.mem.maps a va with
    | none => rw [h0] at hm; cases hm
    | some e0 => rw [h0] at hm; simp only at hm; split at hm
                 · cases hm
                 · exact hm
  | revoke s2 c h k _ R => rw [R.mem] at hm; exact Or.inl hm
  | _ => exact Or.inl hm

theorem mapsep_step {P : Plat} {D : Pid → Prop} {s s' : St} (I : Inv P s) (J : IpcInv P s)
    (B : Blank s) (S : Sep s D) (M : MapSep s D) (st : Step P s s') : MapSep s' D := by
  intro q a hq h va e hm
  have member : s.created a ≠ none → ∃ p, D p ∧ Holds s p a := fun hc => by
    obtain ⟨p, hp, e2⟩ := holder_side J st S hc h
    exact ⟨p, e2.2 hq, hp⟩
  rcases maps_from st hm with h0 | ⟨c, hca, hcm⟩
  · have hc : s.created a ≠ none := fun hn => by rw [(B a hn).2.2.2] at h0; cases h0
    obtain ⟨p, hp, hpa⟩ := member hc
    exact own_step J st S (M p a hp hpa va e h0)
  · have hc : s.created a ≠ none := by
      obtain ⟨hh, k, hk, ho⟩ := hca
      obtain ⟨r, hr, _⟩ := I.origin _ k hk
      rw [← ho, hr]; exact Option.some_ne_none _
    obtain ⟨p, hp, hpa⟩ := member hc
    exact own_step J st S (own_of_held I S ((same_side S hca hpa).2 hp) hcm)

theorem owned_step {P : Plat} {D : Pid → Prop} {s s' : St} (O : Owned s D) {st : Step P s s'}
    {a : Pid} (hb : StepBy st a) (h : D a ∨ ∀ q, D q → Fresh s q → Fresh s' q) :
    Owned s' D := by
  intro q hq
  cases hb with
  | @threadJoin _ t0 _ hf =>
    by_cases e : q = t0
    · subst e
      have hc : D a := h.elim id fun N => by
        have := (N q hq hf).1
        simp [threadJoinPost, setF_apply] at this
        exact this ▸ hq
      simpa [threadJoinPost, setF_apply] using hc
    · simpa [threadJoinPost, setF_apply, e] using O q hq
  | @threadLeave t0 _ =>
    by_cases e : q = t0
    · subst e; simpa [threadLeavePost, setF_apply] using hq
    · simpa [threadLeavePost, setF_apply, e] using O q hq
  | @threadLeaveLeader t0 _ _ =>
    by_cases e : q = t0
    · subst e; simpa [threadLeavePost, setF_apply] using hq
    · simpa [threadLeavePost, setF_apply, e] using O q hq
  | @revoke _ _ _ _ _ R _ => rw [R.ipc]; exact O q hq
  | _ => exact O q hq

end Formal.Cap
