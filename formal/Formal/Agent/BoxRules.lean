/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What the box rules of Box.lean give (F-16). `sortDedup` is taken to keep
only members it was given (`SortKeeps`), as sort and dedup do.
-/
import Formal.Agent.Box.Under

namespace Formal.Agent.Box

def SortKeeps (sortDedup : List Bytes → List Bytes) : Prop := ∀ l, ∀ x ∈ sortDedup l, x ∈ l

variable {dlist : List Bytes → Option Bytes} {sortDedup : List Bytes → List Bytes}

theorem parse_folders_own (hs : SortKeeps sortDedup) {w : Bytes} {b : BoxPolicy}
    (h : parse dlist sortDedup w = some b) : ∀ f ∈ b.folders, ∃ o ∈ OWN, under f o = true := by
  unfold parse at h
  split at h
  · cases h; intro f hf; simp at hf; subst hf; exact ⟨str "/tmp", by simp [OWN], under_refl _⟩
  split at h
  · cases h; exact fun f hf => ⟨f, hf, under_refl f⟩
  split at h
  · cases h; exact fun f hf => ⟨f, hf, under_refl f⟩
  split at h
  · split at h
    · contradiction
    · rename_i fs d ha
      cases h
      intro f hf
      unfold allowed at ha
      dsimp only at ha
      split at ha
      · rename_i fs' d' hf' _
        cases ha
        obtain ⟨x, hx⟩ := folderAll_ok hf' f (hs _ f hf)
        exact (folder_ok hx).2.2.2.2
      · contradiction
  · contradiction

theorem box_write_own (hs : SortKeeps sortDedup) {w p : Bytes} {b : BoxPolicy}
    (h : parse dlist sortDedup w = some b) (hw : mayWrite b.folders p = true) :
    ∃ f ∈ b.folders, under p f = true ∧ ∃ o ∈ OWN, under p o = true := by
  simp only [mayWrite, List.any_eq_true] at hw
  obtain ⟨f, hf, hu⟩ := hw
  obtain ⟨o, ho, uo⟩ := parse_folders_own hs h f hf
  exact ⟨f, hf, hu, o, ho, under_trans hu uo⟩

theorem strict_tmp {b : BoxPolicy} (h : parse dlist sortDedup (str "strict") = some b) : b.folders = [str "/tmp"] := by
  simp [parse] at h; rw [← h]

theorem parse_masks {w : Bytes} {b : BoxPolicy} (h : parse dlist sortDedup w = some b) :
    (b.mask = TTY ||| EXEC ∧ b.dests = []) ∨ (b.mask = TTY ||| EXEC ||| FILES_HOME ∧ b.dests = []) ∨
      (b.mask = TTY ||| EXEC ||| FILES_HOME ||| NET_ANON ∧ b.dests ≠ []) := by
  unfold parse at h
  split at h
  · cases h; exact Or.inl ⟨rfl, rfl⟩
  split at h
  · cases h; exact Or.inr (Or.inl ⟨rfl, rfl⟩)
  split at h
  · cases h; exact Or.inr (Or.inl ⟨rfl, rfl⟩)
  split at h
  · split at h
    · contradiction
    · rename_i fs d _
      cases h
      by_cases e : d.isEmpty
      · refine Or.inr (Or.inl ⟨by simp [e], List.isEmpty_iff.mp e⟩)
      · refine Or.inr (Or.inr ⟨by simp [e], fun z => e (List.isEmpty_iff.mpr z)⟩)
  · contradiction

theorem mask_no_user {w : Bytes} {b : BoxPolicy} (h : parse dlist sortDedup w = some b) :
    b.mask &&& FILES_USER = 0 := by
  rcases parse_masks h with ⟨m, _⟩ | ⟨m, _⟩ | ⟨m, _⟩ <;> rw [m] <;> decide

theorem mask_net {w : Bytes} {b : BoxPolicy} (h : parse dlist sortDedup w = some b) :
    (b.mask &&& NET_ANON ≠ 0) ↔ b.dests ≠ [] := by
  rcases parse_masks h with ⟨m, d⟩ | ⟨m, d⟩ | ⟨m, d⟩ <;> rw [m] <;> simp [d] <;> decide

theorem quiet_presets {w : Bytes} {b : BoxPolicy} (h : parse dlist sortDedup w = some b) (hp : b.preset ≠ .allow) :
    b.dests = [] ∧ b.mask &&& NET_ANON = 0 := by
  unfold parse at h
  split at h
  · cases h; exact ⟨rfl, by decide⟩
  split at h
  · cases h; exact ⟨rfl, by decide⟩
  split at h
  · cases h; exact ⟨rfl, by decide⟩
  split at h
  · split at h
    · contradiction
    · cases h; exact absurd rfl hp
  · contradiction

/-- Not empty: `allow:/tmp/out` leaves /tmp/out/a writable and /tmp/outer not. -/
theorem a_box_allows :
    (parse (fun _ => none) id (str "allow:/tmp/out")).map (fun b => (b.mask, b.folders, b.dests)) =
      some (TTY ||| EXEC ||| FILES_HOME, [str "/tmp/out"], []) ∧
      mayWrite [str "/tmp/out"] (str "/tmp/out/a") = true ∧ mayWrite [str "/tmp/out"] (str "/tmp/outer") = false := by
  decide

end Formal.Agent.Box
