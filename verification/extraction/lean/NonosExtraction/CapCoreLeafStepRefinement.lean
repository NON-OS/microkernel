/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

One step of the walk of the revoke keeps the index well-formed: emptying a slot with
`slot::put` (`idxOk_put_none`, and for a leaf `idxOk_put_leaf`), on the extracted code of
`src/capabilities/core/slot.rs` and `links.rs`. The slot leaves its parent
child list, the list closes over the gap, and no other list changes.
-/

import NonosExtraction.CapCoreLeafRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem cell_of_parV {t : Tables} {c p : SlotRef} (h : parV t c = some p) : cell t c ≠ none := by
  intro hn; unfold parV at h; rw [hn] at h; cases h

/-- **Emptying a slot keeps the index well-formed**, whether or not
    capabilities still name it as their parent: their list stays where it was. -/
theorem idxOk_put_none {t : Tables} (O : IdxOk t) {x p : SlotRef} (hp : parV t x = some p) :
    IdxOk (putV t x none) := by
  have hc := cell_of_parV hp
  obtain ⟨L, hs, hd, hm⟩ := O.inv p
  have hxL : x ∈ L := (hm x).2 hp
  obtain ⟨k, hk, hkx⟩ := List.getElem_of_mem hxL
  obtain ⟨ho, hi⟩ := (sibs_iff _ _ _ _).1 hs
  have hxk := hi k hk
  rw [hkx] at hxk
  have memL : ∀ c ∈ L, parV t c = some p := fun c h => (hm c).1 h
  have hpx : p ≠ x := fun e => O.acyc x (DescV.child (e ▸ hp))
  have hpL : p ∉ L := fun h => O.acyc p (DescV.child (memL p h))
  have inL : ∀ {j c}, L[j]? = some c → c ∈ L := fun h => List.mem_of_getElem? h
  have addrL : ∀ c ∈ L, addrB t c = true := fun c h => O.addr c (cell_of_parV (memL c h))
  have hneq : ∀ {i j : Nat} (hi : i < L.length), L[j]? = some L[i] ↔ j = i :=
    fun hi => nodup_getElem?_eq hd hi
  have hk0 : (lnk t x).prev = none → k = 0 := by
    intro h; rw [hxk.2] at h; split at h
    · assumption
    · exact absurd h (by rw [List.getElem?_eq_getElem (by omega)]; simp)
  have hn : ∀ n, (lnk t x).next = some n → addrB t n = true ∧ n ≠ x := by
    intro n h
    rw [hxk.1] at h
    refine ⟨addrL n (inL h), fun e => ?_⟩
    rw [e, ← hkx, hneq hk] at h; omega
  have hpr : ∀ pr, (lnk t x).prev = some pr →
      addrB t pr = true ∧ pr ≠ x ∧ (lnk t x).next ≠ some pr := by
    intro pr h
    rw [hxk.2] at h
    split at h
    · cases h
    · rename_i h0
      refine ⟨addrL pr (inL h), fun e => ?_, fun e => ?_⟩
      · rw [e, ← hkx, hneq hk] at h; omega
      · rw [hxk.1] at e
        obtain ⟨hj, hj'⟩ := List.getElem?_eq_some_iff.mp h
        rw [← hj', hneq hj] at e; omega
  have hP : (lnk t x).prev = none → parentV t x = some p ∧ (lnk t p).first = some x ∧
      addrB t p = true ∧ p ≠ x ∧ (lnk t x).next ≠ some p := by
    intro h
    have k0 := hk0 h
    have hf : (lnk t p).first = some x := by
      rw [ho, List.head?_eq_getElem?, ← hkx]; subst k0; simp
    refine ⟨by rw [parentV_eq hc (addrL x hxL)]; exact hp, hf, ?_, hpx, fun e => ?_⟩
    · cases ha : addrB t p
      · rw [lnk_of_not_addr ha] at hf; simp [capabilities.core.links.Link.NONE] at hf
      · rfl
    · rw [hxk.1] at e; exact hpL (inL e)
  have hl : ∀ y, lnk (putV t x none) y = unlinkedAt t x p y := fun y => by
    rw [lnk_putV_none hc, lnk_unlinkV (addrL x hxL) hn hpr hP]
  have hpar := parV_putV_none hc
  have hpvL : ∀ c, (lnk t x).prev = some c → c ∈ L := by
    intro c h; rw [hxk.2] at h; split at h
    · cases h
    · exact inL h
  have hnxL : ∀ c, (lnk t x).next = some c → c ∈ L := fun c h => inL (hxk.1 ▸ h)
  have hcell : ∀ y, cell (putV t x none) y = if y = x then none else cell t y := fun y => by
    rw [cell_putV]; by_cases hy : y = x <;> simp [hy, okB_of_cell hc]
  refine ⟨?_, ?_, ?_, ?_⟩
  · intro q
    by_cases hq : q = p
    · rw [hq]
      refine ⟨L.eraseIdx k, ?_, hd.sublist (List.eraseIdx_sublist _ _), ?_⟩
      · rw [sibs_iff]
        have hfirst : (lnk (putV t x none) p).first = if k = 0 then L[1]? else (lnk t p).first := by
          rw [hl]; unfold unlinkedAt; rw [if_neg hpx]
          by_cases k0 : k = 0
          · have e : (lnk t x).prev = none := by rw [hxk.2, if_pos k0]
            have e2 : (lnk t x).next = L[1]? := by rw [hxk.1, k0]
            simp [e, e2, k0]
          · have e : (lnk t x).prev ≠ none := by
              rw [hxk.2, if_neg k0, List.getElem?_eq_getElem (by omega)]; simp
            simp [e, k0]
        rw [hfirst]
        apply sibsAt_erase hk ⟨ho, hi⟩
        intro i hi' hik
        have hci : L[i] ≠ x := fun e => hik ((hd.getElem_inj_iff).1 (e.trans hkx.symm))
        rw [hl]; unfold unlinkedAt; rw [if_neg hci]
        constructor
        · have e : (some L[i] = (lnk t x).prev) ↔ i + 1 = k := by
            rw [hxk.2]; split
            · simp; omega
            · rw [eq_comm, hneq hi']; omega
          by_cases h : i + 1 = k
          · rw [if_pos (e.2 h), if_pos h, hxk.1]
          · rw [if_neg (fun h' => h (e.1 h')), if_neg h]
        · have e : (some L[i] = (lnk t x).next) ↔ i = k + 1 := by
            rw [hxk.1, eq_comm, hneq hi']; omega
          by_cases h : i = k + 1
          · rw [if_pos (e.2 h), if_pos h, hxk.2]
          · rw [if_neg (fun h' => h (e.1 h')), if_neg h]
      · intro y
        rw [mem_eraseIdx_nodup hd hk, hkx, hpar]
        constructor
        · rintro ⟨hyx, hyL⟩; rw [if_neg hyx]; exact memL y hyL
        · intro h
          split at h
          · cases h
          · rename_i hyx; exact ⟨hyx, (hm y).2 h⟩
    · obtain ⟨Lq, hsq, hdq, hmq⟩ := O.inv q
      refine ⟨Lq, ?_, hdq, fun y => ?_⟩
      · have hfq : (lnk (putV t x none) q).first = (lnk t q).first := by
          rw [hl]; unfold unlinkedAt
          split
          · rename_i hqx; rw [hqx]
          · simp [hq]
        rw [hfq]
        apply sibs_frame hsq
        intro c hcq
        have hcp : parV t c = some q := (hmq c).1 hcq
        have hcx : c ≠ x := fun e => hq (by rw [e, hp] at hcp; exact (Option.some.inj hcp).symm)
        have h1 : ¬ some c = (lnk t x).prev := fun e => hq (by
          have := memL c (hpvL c e.symm); rw [hcp] at this; exact Option.some.inj this)
        have h2 : ¬ some c = (lnk t x).next := fun e => hq (by
          have := memL c (hnxL c e.symm); rw [hcp] at this; exact Option.some.inj this)
        rw [hl]; unfold unlinkedAt; simp [hcx, h1, h2]
      · rw [hmq, hpar]
        split
        · rename_i hyx; rw [hyx, hp]; simp [Ne.symm hq]
        · rfl
  · intro y hy
    rw [hcell] at hy
    split at hy
    · exact absurd rfl hy
    · rw [putV_none hc, addrB_setSlot, addrB_unlinkV]; exact O.addr y hy
  · intro y hy
    rw [hpar] at hy
    rw [hl]; unfold unlinkedAt
    split
    · simp
    · rename_i hyx
      rw [if_neg hyx] at hy
      have hf := O.free y hy
      have h1 : ¬ some y = (lnk t x).prev := fun e => by
        have := memL y (hpvL y e.symm); rw [hy] at this; cases this
      have h2 : ¬ some y = (lnk t x).next := fun e => by
        have := memL y (hnxL y e.symm); rw [hy] at this; cases this
      simp [h1, h2, hf]
  · intro y hy
    have cl : Cleared t (putV t x none) p := fun z => by
      rw [hcell]
      split
      · rename_i hz; subst hz; exact Or.inr ⟨rfl, DescV.child hp⟩
      · exact Or.inl rfl
    exact O.acyc y (descV_of_cleared cl hy)

/-- **Emptying a leaf keeps the index well-formed.** -/
theorem idxOk_put_leaf {t : Tables} (O : IdxOk t) {x p : SlotRef} (hp : parV t x = some p)
    (_hleaf : (lnk t x).first = none) : IdxOk (putV t x none) := idxOk_put_none O hp

end NonosExtraction.CapCoreView
