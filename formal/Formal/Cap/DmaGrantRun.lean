/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The DMA grant model of DmaGrant.lean over every reachable state: each step
keeps `Inv`, and the three results follow from it.
-/
import Formal.Cap.DmaGrant

namespace Formal.Cap.DmaGrant

theorem inv_init : Inv init := by
  refine ⟨?_, ?_, ?_, fun _ _ => rfl, ?_, ?_⟩
  · intro _ _ h; cases h
  · intro _ _ h; cases h
  · intro _ _ _ h; cases h
  · intro _ _ h; cases h
  · intro _ _ h; cases h

/-- A frame held or quarantined is not in a run of free frames. -/
theorem off_run {s : St} {base len f : Nat} (hfree : ∀ f, inR base len f = true → s.fs f = .free)
    (h : s.fs f ≠ .free) : inR base len f = false := by
  cases hb : inR base len f
  · rfl
  · exact absurd (hfree f hb) h

theorem inv_map {s : St} {p d e base len : Nat} (I : Inv s) (hc : s.claim d = some (p, e))
    (hfree : ∀ f, inR base len f = true → s.fs f = .free) : Inv (mapSt s p d e base len) := by
  have hnx : s.grants s.next = none := I.fresh _ (Nat.le_refl _)
  have ne : ∀ i, s.grants i ≠ none → i ≠ s.next := fun i h hi => h (hi ▸ hnx)
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro d' f hr
    simp only [mapSt] at hr ⊢
    by_cases h : d' = d ∧ inR base len f = true
    · exact .inl ⟨s.next, ⟨p, d, e, base, len⟩, by simp [h.2], by simp, by simp [h.1]⟩
    · rw [if_neg h] at hr
      rcases I.reach d' f hr with ⟨i, g, hf, hg, hd⟩ | hq
      · have hin := off_run hfree (by rw [hf]; intro x; cases x)
        exact .inl ⟨i, g, by simp [hin, hf], by simp [ne i (by rw [hg]; intro x; cases x), hg], hd⟩
      · have hin := off_run hfree (by rw [hq]; intro x; cases x)
        exact .inr (by simp [hin, hq])
  · intro f i hf
    simp only [mapSt] at hf ⊢
    by_cases hb : inR base len f = true
    · rw [if_pos hb] at hf
      cases hf
      exact ⟨⟨p, d, e, base, len⟩, by simp, hb⟩
    · rw [if_neg hb] at hf
      obtain ⟨g, hg, hr⟩ := I.held f i hf
      exact ⟨g, by simp [ne i (by rw [hg]; intro x; cases x), hg], hr⟩
  · intro i g f hg hr
    simp only [mapSt] at hg ⊢
    by_cases hi : i = s.next
    · rw [if_pos hi] at hg
      cases hg
      simp [hr, hi]
    · rw [if_neg hi] at hg
      have hf := I.covers i g f hg hr
      have hin := off_run hfree (by rw [hf]; intro x; cases x)
      simp [hin, hf]
  · intro i hi
    simp only [mapSt] at hi ⊢
    rw [if_neg (by omega)]
    exact I.fresh i (by omega)
  · intro i g hg
    simp only [mapSt] at hg ⊢
    by_cases hi : i = s.next
    · rw [if_pos hi] at hg
      cases hg
      exact hc
    · rw [if_neg hi] at hg
      exact I.claimed i g hg
  · intro d' f hr
    simp only [mapSt] at hr ⊢
    by_cases h : d' = d ∧ inR base len f = true
    · rw [if_pos h]
      exact ⟨(p, e), h.1 ▸ hc, rfl⟩
    · rw [if_neg h] at hr ⊢
      exact I.tagged d' f hr

/-- The frames of grant `i`, and only they, are held by `i`. -/
theorem held_in {s : St} (I : Inv s) {i : Nat} {g : Grant} (hg : s.grants i = some g) {f : Nat}
    (hf : s.fs f = .held i) : inR g.base g.len f = true := by
  obtain ⟨g', hg', hr⟩ := I.held f i hf
  rw [hg] at hg'
  cases hg'
  exact hr

theorem inv_unmap {s : St} {i : Nat} {g : Grant} {keep : Bool} (I : Inv s)
    (hg : s.grants i = some g) : Inv (unmapSt s i g keep) := by
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro d f hr
    simp only [unmapSt] at hr ⊢
    by_cases h : d = g.dev ∧ inR g.base g.len f = true
    · rw [if_pos h] at hr; cases hr
    · rw [if_neg h] at hr
      rcases I.reach d f hr with ⟨j, g', hf, hg', hd⟩ | hq
      · by_cases hin : inR g.base g.len f = true
        · have := I.covers i g f hg hin
          rw [hf] at this
          cases this
          rw [hg] at hg'
          cases hg'
          exact absurd ⟨hd.symm, hin⟩ h
        · have hj : j ≠ i := by
            intro hj; subst hj; exact hin (held_in I hg hf)
          exact .inl ⟨j, g', by simp [hin, hf], by simp [hj, hg'], hd⟩
      · by_cases hin : inR g.base g.len f = true
        · have := I.covers i g f hg hin
          rw [hq] at this; cases this
        · exact .inr (by simp [hin, hq])
  · intro f j hf
    simp only [unmapSt] at hf ⊢
    by_cases hin : inR g.base g.len f = true
    · rw [if_pos hin] at hf; cases keep <;> cases hf
    · rw [if_neg hin] at hf
      have hj : j ≠ i := by
        intro hj; subst hj; exact hin (held_in I hg hf)
      obtain ⟨g', hg', hr⟩ := I.held f j hf
      exact ⟨g', by simp [hj, hg'], hr⟩
  · intro j g' f hg' hr
    simp only [unmapSt] at hg' ⊢
    by_cases hj : j = i
    · rw [if_pos hj] at hg'; cases hg'
    · rw [if_neg hj] at hg'
      have hf := I.covers j g' f hg' hr
      have hin : inR g.base g.len f = false := by
        cases hb : inR g.base g.len f
        · rfl
        · have := I.covers i g f hg hb
          rw [hf] at this; cases this; exact absurd rfl hj
      simp [hin, hf]
  · intro j hj
    simp only [unmapSt]
    split
    · rfl
    · exact I.fresh j hj
  · intro j g' hg'
    simp only [unmapSt] at hg' ⊢
    by_cases hj : j = i
    · rw [if_pos hj] at hg'; cases hg'
    · rw [if_neg hj] at hg'; exact I.claimed j g' hg'
  · intro d f hr
    simp only [unmapSt] at hr ⊢
    by_cases h : d = g.dev ∧ inR g.base g.len f = true
    · rw [if_pos h] at hr; cases hr
    · rw [if_neg h] at hr; exact I.tagged d f hr

theorem inv_strand {s : St} {i : Nat} {g : Grant} (I : Inv s) (hg : s.grants i = some g) :
    Inv (strandSt s i g) := by
  refine ⟨?_, ?_, ?_, ?_, ?_, I.tagged⟩
  · intro d f hr
    simp only [strandSt] at hr ⊢
    by_cases hin : inR g.base g.len f = true
    · exact .inr (by simp [hin])
    · rcases I.reach d f hr with ⟨j, g', hf, hg', hd⟩ | hq
      · have hj : j ≠ i := by
          intro hj; subst hj; exact hin (held_in I hg hf)
        exact .inl ⟨j, g', by simp [hin, hf], by simp [hj, hg'], hd⟩
      · exact .inr (by simp [hin, hq])
  · intro f j hf
    simp only [strandSt] at hf ⊢
    by_cases hin : inR g.base g.len f = true
    · rw [if_pos hin] at hf; cases hf
    · rw [if_neg hin] at hf
      have hj : j ≠ i := by
        intro hj; subst hj; exact hin (held_in I hg hf)
      obtain ⟨g', hg', hr⟩ := I.held f j hf
      exact ⟨g', by simp [hj, hg'], hr⟩
  · intro j g' f hg' hr
    simp only [strandSt] at hg' ⊢
    by_cases hj : j = i
    · rw [if_pos hj] at hg'; cases hg'
    · rw [if_neg hj] at hg'
      have hf := I.covers j g' f hg' hr
      have hin : inR g.base g.len f = false := by
        cases hb : inR g.base g.len f
        · rfl
        · have := I.covers i g f hg hb
          rw [hf] at this; cases this; exact absurd rfl hj
      simp [hin, hf]
  · intro j hj
    simp only [strandSt]
    split
    · rfl
    · exact I.fresh j hj
  · intro j g' hg'
    simp only [strandSt] at hg' ⊢
    by_cases hj : j = i
    · rw [if_pos hj] at hg'; cases hg'
    · rw [if_neg hj] at hg'; exact I.claimed j g' hg'

theorem inv_claim {s : St} {d : Nat} {c : Option (Nat × Nat)} (I : Inv s)
    (hn : s.claim d = none) : Inv (claimSt s d c) := by
  have hc : ∀ i g, s.grants i = some g → g.dev ≠ d := fun i g hg hd => by
    have := I.claimed i g hg; rw [hd, hn] at this; cases this
  refine ⟨I.reach, I.held, I.covers, I.fresh, ?_, ?_⟩
  · intro i g hg
    simp only [claimSt]
    rw [if_neg (hc i g hg)]
    exact I.claimed i g hg
  · intro d' f hr
    obtain ⟨c', hc', ht⟩ := I.tagged d' f hr
    have hd : d' ≠ d := fun hd => by rw [hd, hn] at hc'; cases hc'
    simp only [claimSt]
    rw [if_neg hd]
    exact ⟨c', hc', ht⟩

theorem inv_drop {s : St} {d : Nat} (I : Inv s) (hng : ∀ i g, s.grants i = some g → g.dev ≠ d) :
    Inv (dropSt s d) := by
  refine ⟨?_, I.held, I.covers, I.fresh, ?_, ?_⟩
  · intro d' f hr
    simp only [dropSt] at hr ⊢
    by_cases hd : d' = d
    · rw [if_pos hd] at hr; cases hr
    · rw [if_neg hd] at hr; exact I.reach d' f hr
  · intro i g hg
    simp only [dropSt]
    rw [if_neg (hng i g hg)]
    exact I.claimed i g hg
  · intro d' f hr
    simp only [dropSt] at hr ⊢
    by_cases hd : d' = d
    · rw [if_pos hd] at hr; cases hr
    · rw [if_neg hd] at hr ⊢; exact I.tagged d' f hr

theorem inv_step {s s' : St} (I : Inv s) (h : Step s s') : Inv s' := by
  cases h with
  | map p d e base len hc hfree => exact inv_map I hc hfree
  | unmap i g keep hg => exact inv_unmap I hg
  | stranded i g hg => exact inv_strand I hg
  | claim d p e hn => exact inv_claim I hn
  | drop d hng => exact inv_drop I hng

theorem inv_reach {s : St} (h : Reach s) : Inv s := by
  induction h with
  | init => exact inv_init
  | step _ st ih => exact inv_step ih st

/-- **No frame a device reaches is free**: a frame the allocator may hand out
again is out of every IOMMU domain and every unconfined grant. -/
theorem reach_not_free {s : St} (h : Reach s) {d f : Nat} (hr : s.reach d f = true) :
    s.fs f ≠ .free := by
  rcases (inv_reach h).reach d f hr with ⟨i, g, hf, _, _⟩ | hq
  · rw [hf]; intro x; cases x
  · rw [hq]; intro x; cases x

/-- **A device reaches a frame only through its own grant**, made under the
live claim on it by the holder of that claim, or the frame is quarantined. -/
theorem reach_granted {s : St} (h : Reach s) {d f : Nat} (hr : s.reach d f = true) :
    (∃ i g, s.fs f = .held i ∧ s.grants i = some g ∧ g.dev = d ∧
      s.claim d = some (g.pid, g.epoch)) ∨ s.fs f = .quar := by
  have I := inv_reach h
  rcases I.reach d f hr with ⟨i, g, hf, hg, hd⟩ | hq
  · exact .inl ⟨i, g, hf, hg, hd, hd ▸ I.claimed i g hg⟩
  · exact .inr hq

/-- **Quarantine is never lifted**: no step frees or regrants such a frame. -/
theorem quarantine_stays {s s' : St} (h : Reach s) (st : Step s s') {f : Nat}
    (hq : s.fs f = .quar) : s'.fs f = .quar := by
  have I := inv_reach h
  cases st with
  | map p d e base len hc hfree =>
    have hin := off_run hfree (by rw [hq]; intro x; cases x)
    simp [mapSt, hin, hq]
  | unmap i g keep hg =>
    have hin : inR g.base g.len f = false := by
      cases hb : inR g.base g.len f
      · rfl
      · have := I.covers i g f hg hb; rw [hq] at this; cases this
    simp [unmapSt, hin, hq]
  | stranded i g hg =>
    simp only [strandSt]; split <;> simp_all
  | claim d p e hn => exact hq
  | drop d hng => exact hq

/-- **A device reaches only what its present claim was given**: each frame
it reaches carries the claim it is under now, so a frame stranded under an
earlier claim is out of its reach once that claim is dropped. -/
theorem reach_this_claim {s : St} (h : Reach s) {d f : Nat} (hr : s.reach d f = true) :
    ∃ c, s.claim d = some c ∧ s.tag d f = some c :=
  (inv_reach h).tagged d f hr

/-- **A device with no claim reaches nothing**: stranded under a claim and
then dropped, its frames stay quarantined and out of reach of the device. -/
theorem unclaimed_reaches_nothing {s : St} (h : Reach s) {d f : Nat}
    (hn : s.claim d = none) : s.reach d f = false := by
  cases hr : s.reach d f
  · rfl
  · obtain ⟨c, hc, _⟩ := reach_this_claim h hr
    rw [hn] at hc; cases hc

/-- The model is not empty: a claim, then a map, and device 0 reaches frame 0. -/
theorem a_device_reaches_its_grant : ∃ s, Reach s ∧ s.reach 0 0 = true := by
  let s1 := claimSt init 0 (some (1, 0))
  have r1 : Reach s1 := .step .init (.claim init 0 1 0 rfl)
  have r2 : Reach (mapSt s1 1 0 0 0 1) :=
    .step r1 (.map s1 1 0 0 0 1 (by simp [s1, claimSt]) (fun _ _ => rfl))
  exact ⟨_, r2, by simp [mapSt, inR]⟩

end Formal.Cap.DmaGrant
