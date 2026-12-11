/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Tables that differ only in a mask.** `SameShape t u`: every row of `u`
has the live flag, slots and links of the row of `t`. Every view the
capability core invariants read (`cell`, `lnk`, `okB`, `addrB`, `liveB`,
`parV`, `DescV`, `Sibs`, the row count) is the same on both.
-/

import NonosExtraction.CapCoreMaskDeleteRefinement

open Aeneas Aeneas.Std Result NonosExtraction.CapCoreView Formal.Cap nonos_m_capabilities_core_step

set_option linter.unusedSimpArgs false

namespace NonosExtraction.CapCoreMask

/-- Tables with the same rows but for their masks. -/
def SameShape (t u : Tables) : Prop :=
  ∀ p : Nat, u.val[p]?.map (fun T : capabilities.core.types.Table => (T.live, T.slots, T.links)) =
    t.val[p]?.map (fun T : capabilities.core.types.Table => (T.live, T.slots, T.links))

theorem shape_row {t u : Tables} (h : SameShape t u) (p : Nat) :
    (∃ T U, t.val[p]? = some T ∧ u.val[p]? = some U ∧ U.live = T.live ∧ U.slots = T.slots ∧
      U.links = T.links) ∨ (t.val[p]? = none ∧ u.val[p]? = none) := by
  have e := h p
  cases ht : t.val[p]? with
  | none => rw [ht] at e; cases hu : u.val[p]? with
    | none => exact Or.inr ⟨rfl, rfl⟩
    | some U => rw [hu] at e; cases e
  | some T => rw [ht] at e; cases hu : u.val[p]? with
    | none => rw [hu] at e; cases e
    | some U =>
      rw [hu] at e; simp only [Option.map_some, Option.some.injEq, Prod.mk.injEq] at e
      exact Or.inl ⟨T, U, rfl, rfl, e.1, e.2.1, e.2.2⟩

theorem cell_shape {t u : Tables} (h : SameShape t u) (x : SlotRef) : cell u x = cell t x := by
  unfold cell
  rcases shape_row h x.pid.val with ⟨T, U, ht, hu, hl, hs, _⟩ | ⟨ht, hu⟩
  · rw [ht, hu]; simp only [hl, hs]
  · rw [ht, hu]

theorem lnk_shape {t u : Tables} (h : SameShape t u) (x : SlotRef) : lnk u x = lnk t x := by
  unfold lnk
  rcases shape_row h x.pid.val with ⟨T, U, ht, hu, hl, _, hk⟩ | ⟨ht, hu⟩
  · rw [ht, hu]; simp only [hl, hk]
  · rw [ht, hu]

theorem okB_shape {t u : Tables} (h : SameShape t u) (p hd : Std.U32) : okB u p hd = okB t p hd := by
  unfold okB
  rcases shape_row h p.val with ⟨T, U, ht, hu, hl, hs, _⟩ | ⟨ht, hu⟩
  · rw [ht, hu]; simp only [hl, hs]
  · rw [ht, hu]

theorem addrB_shape {t u : Tables} (h : SameShape t u) (x : SlotRef) : addrB u x = addrB t x := by
  unfold addrB
  rcases shape_row h x.pid.val with ⟨T, U, ht, hu, hl, _, hk⟩ | ⟨ht, hu⟩
  · rw [ht, hu]; simp only [hl, hk]
  · rw [ht, hu]

theorem liveB_shape {t u : Tables} (h : SameShape t u) (p : Std.U32) : liveB u p = liveB t p := by
  unfold liveB
  rcases shape_row h p.val with ⟨T, U, ht, hu, hl, _, _⟩ | ⟨ht, hu⟩
  · rw [ht, hu]; simp only [hl]
  · rw [ht, hu]

theorem parV_shape {t u : Tables} (h : SameShape t u) (x : SlotRef) : parV u x = parV t x := by
  unfold parV; rw [cell_shape h]

theorem shape_symm {t u : Tables} (h : SameShape t u) : SameShape u t := fun p => (h p).symm

theorem descV_shape {t u : Tables} (h : SameShape t u) {y a : SlotRef} (d : DescV t y a) :
    DescV u y a := by
  induction d with
  | child hp => exact DescV.child (by rw [parV_shape h]; exact hp)
  | up _ hp ih => exact DescV.up ih (by rw [parV_shape h]; exact hp)

theorem sibs_shape {t u : Tables} (h : SameShape t u) {o pr : Option SlotRef} {l : List SlotRef}
    (d : Sibs t o pr l) : Sibs u o pr l := by
  induction d with
  | nil pr => exact Sibs.nil pr
  | cons hp _ ih => exact Sibs.cons (by rw [lnk_shape h]; exact hp) (by rw [lnk_shape h]; exact ih)

theorem length_shape {t u : Tables} (h : SameShape t u) : u.val.length = t.val.length := by
  apply Nat.le_antisymm
  · by_contra hc
    rcases shape_row h t.val.length with ⟨T, U, ht, _⟩ | ⟨_, hu⟩
    · simp at ht
    · rw [List.getElem?_eq_none_iff] at hu; omega
  · by_contra hc
    rcases shape_row h u.val.length with ⟨T, U, _, hu, _⟩ | ⟨ht, _⟩
    · simp at hu
    · rw [List.getElem?_eq_none_iff] at ht; omega

/-- The invariant of `narrow_loop`, over its state (tables, clock, count, slot). -/
def NarrowInv (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (s0 : St) (pid : Std.U32)
    (m : Std.U64) (n : Nat) (st : Tables × Std.U64 × Std.Usize × Std.Usize) : Prop :=
  Good P kd st.1 ∧ st.1.val.length = n ∧ liveB st.1 pid = true ∧ 1 ≤ st.2.2.2.val ∧ st.2.2.2.val ≤ 4096 ∧
  st.2.2.1.val ≤ st.2.2.2.val ∧
  (∀ hd : Std.U32, hd.val < st.2.2.2.val → ∀ k, cell st.1 ⟨pid, hd⟩ = some k →
    Formal.has m.val k.class.val = true) ∧
  st.2.1.val + (4096 - st.2.2.2.val) ≤ U64.max ∧ MReached P kd s0 st.1 st.2.1 pid.val m.val
    st.2.2.1.val

end NonosExtraction.CapCoreMask
