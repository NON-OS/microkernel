/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`slot::reparent` over a well-formed index (`reparent_spec`), on the extracted
code of `src/capabilities/core/slot.rs`: it ends, keeps the index
well-formed, and every capability whose parent was `from` now has parent
`to`; nothing else changes. Each pass moves one child off `from` list, so
the number of `from` children falls. `to` must not be `from` nor derived
from it, and must be addressable.
-/

import NonosExtraction.CapCoreReparentPassRefinement
import NonosExtraction.CapCoreRowsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

attribute [local instance] Classical.propDecidable

/-- The capability with its parent re-pointed from `fr` to `tp`. -/
def repoint (fr : SlotRef) (tp : Option SlotRef) (k : Cap) : Cap :=
  if k.parent = some fr then { k with parent := tp } else k

theorem addrB_putV (t : Tables) (s : SlotRef) (v : Option Cap) (y : SlotRef) :
    addrB (putV t s v) y = addrB t y := by
  unfold putV
  split
  · simp only
    have h1 : addrB (if (cell t s).isSome then unlinkV t s else t) y = addrB t y := by
      split
      · exact addrB_unlinkV t s y
      · rfl
    split <;> simp [addrB_linkV, addrB_setSlot, h1]
  · rfl

theorem okB_linkV (t : Tables) (x : SlotRef) (pid h : Std.U32) :
    okB (linkV t x) pid h = okB t pid h := by
  unfold linkV
  split
  · rfl
  · split
    · simp only [okB_setLink]; split <;> simp [okB_setLink]
    · rfl

theorem okB_putV (t : Tables) (s : SlotRef) (v : Option Cap) (pid h : Std.U32) :
    okB (putV t s v) pid h = okB t pid h := by
  unfold putV
  split
  · simp only
    have h1 : okB (if (cell t s).isSome then unlinkV t s else t) pid h = okB t pid h := by
      split
      · exact okB_unlinkV t s pid h
      · rfl
    split <;> simp [okB_linkV, okB_setSlot, h1]
  · rfl

/-- `fr` children, by position. -/
noncomputable def Kids (t0 u : Tables) (fr : SlotRef) : Finset (Nat × Nat) :=
  (Pos t0).filter (fun q => ∃ y, key y = q ∧ parV u y = some fr)

/-- Where the loop is: every capability as it was, or re-pointed from `fr`. -/
def Moved (u0 u : Tables) (fr : SlotRef) (tp : Option SlotRef) : Prop :=
  ∀ y, cell u y = cell u0 y ∨
    ∃ k, cell u0 y = some k ∧ k.parent = some fr ∧ cell u y = some { k with parent := tp }

theorem reparent_loop_spec (u0 : Tables) (fr : SlotRef) (tp : Option SlotRef) (u : Tables)
    (O : IdxOk u) (hm : Moved u0 u fr tp) (hr : SameRows u0 u)
    (hokr : ∀ pid h, okB u pid h = okB u0 pid h)
    (hto : ∀ z, tp = some z → addrB u z = true ∧ z ≠ fr ∧ ¬ DescV u z fr) :
    capabilities.core.slot.reparent_loop u fr tp ⦃ r =>
      IdxOk r ∧ Moved u0 r fr tp ∧ SameRows u0 r ∧ (∀ pid h, okB r pid h = okB u0 pid h) ∧
      (∀ y, parV r y ≠ some fr) ⦄ := by
  unfold capabilities.core.slot.reparent_loop
  apply loop.spec_decr_nat
    (measure := fun st : Tables => (Kids u0 st fr).card)
    (inv := fun st : Tables => IdxOk st ∧ Moved u0 st fr tp ∧ SameRows u0 st ∧
      (∀ pid h, okB st pid h = okB u0 pid h) ∧
      ∀ z, tp = some z → addrB st z = true ∧ z ≠ fr ∧ ¬ DescV st z fr)
  · intro st ⟨Os, hms, hrs, hoks, htos⟩
    have hb : ∀ c (kc : Cap), (lnk st fr).first = some c → cell st c = some kc →
        capabilities.core.slot.reparent_loop.body fr tp st =
          ok (cont (putV st c (some { kc with parent := tp }))) := fun c kc hf hc => by
      obtain ⟨r, hr, he⟩ := WP.spec_imp_exists (reparent_body_post st fr tp c kc hf hc)
      rw [hr, he]
    rcases hf : (lnk st fr).first with _ | c
    · unfold capabilities.core.slot.reparent_loop.body
      rw [at_spec]; simp only [bind_tc_ok, hf, WP.spec_ok]
      exact ⟨Os, hms, hrs, hoks, fun y => first_none_leaf Os.inv hf y⟩
    · have hpc := first_child Os.inv hf
      obtain ⟨kc, hkc⟩ : ∃ kc, cell st c = some kc := Option.ne_none_iff_exists'.mp (cell_of_parV hpc)
      rw [hb c kc hf hkc]
      simp only [WP.spec_ok]
      have hkp : kc.parent = some fr := by unfold parV at hpc; rw [hkc] at hpc; exact hpc
      have hcn : cell st c ≠ none := by rw [hkc]; simp
      have hcell : ∀ y, cell (putV st c (some { kc with parent := tp })) y =
          if y = c then some { kc with parent := tp } else cell st y := fun y => by
        rw [cell_putV]; by_cases hy : y = c <;> simp [hy, okB_of_cell hcn]
      have hpar : ∀ y, parV (putV st c (some { kc with parent := tp })) y =
          if y = c then tp else parV st y := fun y => by
        unfold parV; rw [hcell]; split <;> rfl
      have htpfr : tp ≠ some fr := fun e => by
        obtain ⟨-, h, -⟩ := htos fr e; exact h rfl
      have hzc : ∀ z, tp = some z → z ≠ c ∧ ¬ DescV st z c := fun z hz => by
        obtain ⟨-, -, hd⟩ := htos z hz
        refine ⟨fun e => hd (e ▸ DescV.child hpc), fun h => hd (descV_trans h (DescV.child hpc))⟩
      refine ⟨⟨idxOk_reparent_pass Os hpc hkc tp (fun z hz =>
          ⟨(htos z hz).1, (hzc z hz).1, (hzc z hz).2⟩), ?_, rows_trans hrs (rows_putV _ _ _),
          fun pid h => by rw [okB_putV]; exact hoks pid h, ?_⟩, ?_⟩
      · intro y
        rw [hcell]
        split
        · rename_i e; subst e
          rcases hms y with h | ⟨k, h1, h2, h3⟩
          · exact Or.inr ⟨kc, h ▸ hkc, hkp, rfl⟩
          · rw [hkc] at h3; cases h3; exact absurd hkp htpfr
        · exact hms y
      · intro z hz
        obtain ⟨ha, hne, hd⟩ := htos z hz
        refine ⟨by rw [addrB_putV]; exact ha, hne, fun h => ?_⟩
        have hux : parV (putV st c (some { kc with parent := tp })) c = some z := by
          rw [hpar, if_pos rfl, hz]
        rcases descV_split (t := st) hux (fun y hy => by rw [hpar, if_neg hy]) h with h1 | ⟨h1, -⟩
        · exact hd h1
        · rcases h1 with e | h1
          · exact (hzc z hz).1 e
          · exact (hzc z hz).2 h1
      · apply Finset.card_lt_card
        rw [Finset.ssubset_iff_of_subset]
        · refine ⟨key c, Finset.mem_filter.2 ⟨key_mem_pos (?_), c, rfl, hpc⟩, ?_⟩
          · rcases hms c with h | ⟨k, h1, -, -⟩
            · rw [← h]; exact hcn
            · rw [h1]; simp
          · intro hmem
            obtain ⟨-, w, hw, hwp⟩ := Finset.mem_filter.1 hmem
            rw [key_inj hw, hpar, if_pos rfl] at hwp
            exact htpfr hwp
        · intro q hq
          obtain ⟨hq, w, hw, hwp⟩ := Finset.mem_filter.1 hq
          rw [hpar] at hwp
          split at hwp
          · exact absurd hwp htpfr
          · exact Finset.mem_filter.2 ⟨hq, w, hw, hwp⟩
  · exact ⟨O, hm, hr, hokr, hto⟩

/-- **`reparent` over a well-formed index.** -/
theorem reparent_spec (u : Tables) (fr : SlotRef) (tp : Option SlotRef) (O : IdxOk u)
    (hto : ∀ z, tp = some z → addrB u z = true ∧ z ≠ fr ∧ ¬ DescV u z fr) :
    capabilities.core.slot.reparent u fr tp ⦃ r =>
      IdxOk r ∧ SameRows u r ∧ (∀ pid h, okB r pid h = okB u pid h) ∧
      ∀ y, cell r y = (cell u y).map (repoint fr tp) ⦄ := by
  unfold capabilities.core.slot.reparent
  apply WP.spec_mono (reparent_loop_spec u fr tp u O (fun _ => Or.inl rfl) (rows_refl u)
    (fun _ _ => rfl) hto)
  rintro r ⟨Or, hm, hrows, hoks, hno⟩
  refine ⟨Or, hrows, hoks, fun y => ?_⟩
  rcases hm y with h | ⟨k, h1, h2, h3⟩
  · rw [h]
    cases e : cell u y with
    | none => rfl
    | some k =>
      have : k.parent ≠ some fr := fun hp => hno y (by unfold parV; rw [h, e]; exact hp)
      simp [repoint, this]
  · rw [h3, h1]; simp [repoint, h2]

end NonosExtraction.CapCoreView
