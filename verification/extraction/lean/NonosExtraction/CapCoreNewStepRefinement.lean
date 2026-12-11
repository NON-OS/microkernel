/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Filling an empty slot keeps the index well-formed (`idxOk_put_new`), on the
extracted code of `src/capabilities/core/slot.rs` and `links.rs`: `put` of a
capability whose parent is held, into an addressable empty slot no
capability names as its parent, heads the child list of the parent with the new
slot, and changes no other list. Copy, Mint and Move each fill a slot this
way.
-/

import NonosExtraction.CapCoreLinkEntryRefinement
import NonosExtraction.CapCoreLeafStepRefinement
import NonosExtraction.CapCoreDescSetRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem putV_new {t : Tables} {x : SlotRef} {k : Cap} (hx : cell t x = none)
    (hok : okB t x.pid x.handle = true) :
    putV t x (some k) = linkV (setSlot t x (some k)) x := by
  unfold putV
  simp [hok, hx]

/-- A new slot that nothing names as parent starts no chain that ends
    through it: chains after linking it are chains before, except from it. -/
theorem descV_of_new {t u : Tables} {x : SlotRef}
    (hno : ∀ c, parV u c ≠ some x) (hu : ∀ y, y ≠ x → parV u y = parV t y)
    {z y : SlotRef} (hz : z ≠ x) (h : DescV u z y) : DescV t z y := by
  induction h with
  | child hp => exact DescV.child ((hu _ hz).symm.trans hp)
  | up hw hp ih =>
    refine DescV.up ih ((hu _ ?_).symm.trans hp)
    intro e
    obtain ⟨c, hc⟩ := descV_has_child hw
    exact hno c (e ▸ hc)

theorem addrB_linkV (t : Tables) (x y : SlotRef) : addrB (linkV t x) y = addrB t y := by
  unfold linkV
  split
  · rfl
  · split
    · simp only [addrB_setLink]; split <;> simp [addrB_setLink]
    · rfl

theorem linkedAt_setSlot (t : Tables) (s : SlotRef) (v : Option Cap) (x p y : SlotRef) :
    linkedAt (setSlot t s v) x p y = linkedAt t x p y := by
  simp [linkedAt, lnk_setSlot]

/-- **Filling an empty slot keeps the index well-formed.** -/
theorem idxOk_put_new {t : Tables} (O : IdxOk t) {x p : SlotRef} {k : Cap}
    (hx : cell t x = none) (hok : okB t x.pid x.handle = true) (hxa : addrB t x = true)
    (hk : k.parent = some p) (hp : cell t p ≠ none) (hno : ∀ y, parV t y ≠ some x) :
    IdxOk (putV t x (some k)) := by
  have hpa := O.addr p hp
  have hpx : p ≠ x := fun e => hp (e ▸ hx)
  have hcell1 : ∀ y, cell (setSlot t x (some k)) y = if y = x then some k else cell t y :=
    fun y => cell_setSlot t x (some k) y hok
  have hpar1 : parentV (setSlot t x (some k)) x = some p := by
    rw [parentV_eq (by rw [hcell1]; simp) (by rw [addrB_setSlot]; exact hxa)]
    unfold parV; rw [hcell1]; simpa using hk
  have hh : ∀ h, (lnk (setSlot t x (some k)) p).first = some h →
      addrB (setSlot t x (some k)) h = true ∧ h ≠ x ∧ h ≠ p := by
    intro h e
    rw [lnk_setSlot] at e
    have hph := first_child O.inv e
    refine ⟨by rw [addrB_setSlot]; exact O.addr h (cell_of_parV hph),
      fun e2 => (cell_of_parV hph) (e2 ▸ hx), fun e2 => O.acyc p (DescV.child (e2 ▸ hph))⟩
  have hl : ∀ y, lnk (putV t x (some k)) y = linkedAt t x p y := fun y => by
    rw [putV_new hx hok, lnk_linkV hpar1 (by rw [addrB_setSlot]; exact hxa)
      (by rw [addrB_setSlot]; exact hpa) hpx hh, linkedAt_setSlot]
  have hcell : ∀ y, cell (putV t x (some k)) y = if y = x then some k else cell t y := fun y => by
    rw [putV_new hx hok, cell_linkV, hcell1]
  have hpar : ∀ y, parV (putV t x (some k)) y = if y = x then some p else parV t y := fun y => by
    unfold parV; rw [hcell]; split
    · simpa using hk
    · rfl
  have hxfree : parV t x = none := by unfold parV; rw [hx]; rfl
  have hxf := O.free x hxfree
  have hxfirst : (lnk t x).first = none := by
    cases e : (lnk t x).first with
    | none => rfl
    | some c => exact absurd (first_child O.inv e) (hno c)
  have haddr : ∀ y, addrB (putV t x (some k)) y = addrB t y := fun y => by
    rw [putV_new hx hok, addrB_linkV, addrB_setSlot]
  refine ⟨?_, ?_, ?_, ?_⟩
  · intro q
    by_cases hqp : q = p
    · rw [hqp]
      obtain ⟨L, hs, hd, hm⟩ := O.inv p
      obtain ⟨ho, hi⟩ := (sibs_iff _ _ _ _).1 hs
      have hxL : x ∉ L := fun h => by have := (hm x).1 h; rw [hxfree] at this; cases this
      refine ⟨x :: L, ?_, List.nodup_cons.2 ⟨hxL, hd⟩, fun y => ?_⟩
      · have hf : (lnk (putV t x (some k)) p).first = some x := by
          rw [hl]; unfold linkedAt; rw [if_neg hpx]; simp
        rw [hf]
        refine Sibs.cons (by rw [hl]; unfold linkedAt; simp) ?_
        have hn : (lnk (putV t x (some k)) x).next = L.head? := by
          rw [hl]; unfold linkedAt; simp [ho]
        rw [hn, sibs_iff]
        refine ⟨rfl, fun i hi' => ?_⟩
        have hLx : L[i] ≠ x := fun e => hxL (e ▸ List.getElem_mem hi')
        have hLp : L[i] ≠ p := fun e => O.acyc p (DescV.child (e ▸ (hm _).1 (List.getElem_mem hi')))
        have h2 := hi i hi'
        rw [hl]; unfold linkedAt
        rw [if_neg hLx, if_neg hLp]
        by_cases hi0 : i = 0
        · subst hi0
          have : some L[0] = (lnk t p).first := by rw [ho, List.head?_eq_getElem?]; simp
          rw [if_pos this]
          exact ⟨h2.1, by simp⟩
        · have : ¬ some L[i] = (lnk t p).first := fun e => by
            rw [ho, List.head?_eq_getElem?, eq_comm, nodup_getElem?_eq hd hi'] at e; omega
          rw [if_neg this, h2.1, h2.2, if_neg hi0, if_neg hi0]
          exact ⟨rfl, rfl⟩
      · rw [List.mem_cons, hm, hpar]
        by_cases hyx : y = x
        · simp [hyx]
        · simp [hyx]
    · by_cases hqx : q = x
      · rw [hqx]
        refine ⟨[], ?_, List.nodup_nil, fun y => ?_⟩
        · have : (lnk (putV t x (some k)) x).first = none := by
            rw [hl]; unfold linkedAt; simp [hxfirst]
          rw [this]; exact Sibs.nil none
        · rw [hpar]; constructor
          · intro h; cases h
          · intro h; split at h
            · exact absurd (Option.some.inj h) hpx
            · exact absurd h (hno y)
      · obtain ⟨Lq, hsq, hdq, hmq⟩ := O.inv q
        refine ⟨Lq, ?_, hdq, fun y => ?_⟩
        · have hfq : (lnk (putV t x (some k)) q).first = (lnk t q).first := by
            rw [hl]; unfold linkedAt; rw [if_neg hqx, if_neg hqp]
            split <;> rfl
          rw [hfq]
          apply sibs_frame hsq
          intro c hcq
          have hcp : parV t c = some q := (hmq c).1 hcq
          have hcx : c ≠ x := fun e => by rw [e, hxfree] at hcp; cases hcp
          rw [hl]; unfold linkedAt
          rw [if_neg hcx]
          split
          · rename_i hcp'; subst hcp'; simp
          · split
            · rename_i _ hh2
              have := first_child O.inv hh2.symm
              rw [hcp] at this; exact absurd (Option.some.inj this) hqp
            · exact ⟨rfl, rfl⟩
        · rw [hmq, hpar]
          split
          · rename_i hyx; rw [hyx, hxfree]; simp [Ne.symm hqp]
          · rfl
  · intro y hy
    rw [haddr]
    rw [hcell] at hy
    split at hy
    · rename_i e; rw [e]; exact hxa
    · exact O.addr y hy
  · intro y hy
    rw [hpar] at hy
    split at hy
    · cases hy
    · rename_i hyx
      have hf := O.free y hy
      rw [hl]; unfold linkedAt
      rw [if_neg hyx]
      split
      · rename_i hyp; subst hyp; simpa using hf
      · split
        · rename_i hh2
          have := first_child O.inv hh2.symm
          rw [hy] at this; cases this
        · exact hf
  · intro y hy
    have hno' : ∀ c, parV (putV t x (some k)) c ≠ some x := fun c e => by
      rw [hpar] at e
      split at e
      · exact hpx (Option.some.inj e)
      · exact hno c e
    by_cases hyx : y = x
    · subst hyx
      obtain ⟨c, hc⟩ := descV_has_child hy
      exact hno' c hc
    · exact O.acyc y (descV_of_new hno' (fun z hz => by rw [hpar, if_neg hz]) hyx hy)

end NonosExtraction.CapCoreView
