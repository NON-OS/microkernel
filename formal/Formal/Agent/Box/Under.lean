/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What `under` and `folder` of the agent box give (Box.lean): a separator
after the folder, transitivity, and the shape of every folder a box
accepts.
-/
import Formal.Agent.Box

namespace Formal.Agent.Box

theorem under_iff (p f : Bytes) :
    under p f = true ↔ ∃ r, p = f ++ r ∧ (r = [] ∨ r.head? = some SLASH) := by
  constructor
  · intro h
    simp only [under, Bool.and_eq_true] at h
    obtain ⟨t, ht⟩ := List.isPrefixOf_iff_prefix.mp h.1
    subst ht
    refine ⟨t, rfl, ?_⟩
    have h2 := h.2
    rw [List.drop_left] at h2
    match t, h2 with
    | [], _ => exact Or.inl rfl
    | c :: _, h2 => simp at h2; exact Or.inr (by simp [h2])
  · rintro ⟨r, rfl, hr⟩
    simp only [under, Bool.and_eq_true]
    refine ⟨List.isPrefixOf_iff_prefix.mpr (List.prefix_append f r), ?_⟩
    rw [List.drop_left]
    rcases hr with rfl | hr
    · rfl
    · match r, hr with
      | c :: _, hr => simp at hr; simp [hr]

theorem under_sep {f r : Bytes} {c : Nat} (h : under (f ++ c :: r) f = true) : c = SLASH := by
  obtain ⟨t, ht, h2⟩ := (under_iff _ _).mp h
  have := List.append_cancel_left ht
  subst this
  simpa using h2

theorem under_refl (f : Bytes) : under f f = true := (under_iff f f).mpr ⟨[], by simp, Or.inl rfl⟩

theorem under_trans {p f o : Bytes} (h1 : under p f = true) (h2 : under f o = true) : under p o = true := by
  obtain ⟨r2, rfl, c2⟩ := (under_iff _ _).mp h1
  obtain ⟨r1, rfl, c1⟩ := (under_iff _ _).mp h2
  apply (under_iff _ _).mpr
  refine ⟨r1 ++ r2, by simp, ?_⟩
  rcases c1 with rfl | c1
  · simpa using c2
  · match r1, c1 with
    | c :: _, c1 => exact Or.inr (by simpa using c1)

theorem folder_ok {item f : Bytes} (h : folder item = some f) :
    f = item ∧ f.head? = some SLASH ∧ f.tail.all (fun b => 33 ≤ b && b ≤ 126) = true ∧
      (parts f.tail).any badPart = false ∧ ∃ o ∈ OWN, under f o = true := by
  unfold folder at h
  split at h
  · rename_i c rest
    split at h
    · contradiction
    · rename_i hc
      split at h
      · contradiction
      · rename_i hp
        split at h
        · contradiction
        · rename_i hb
          split at h
          · contradiction
          · rename_i ho
            cases h
            simp at hc hp hb ho
            refine ⟨rfl, by simp [hc], by simpa using hp, by simpa using hb, ?_⟩
            obtain ⟨o, mo, uo⟩ := ho
            exact ⟨o, mo, uo⟩
  · contradiction

theorem folderAll_ok : ∀ {xs fs : List Bytes}, folderAll xs = some fs → ∀ f ∈ fs, ∃ x, folder x = some f
  | [], fs, h, f, hf => by simp [folderAll] at h; subst h; simp at hf
  | x :: xs, fs, h, f, hf => by
    unfold folderAll at h
    split at h
    · rename_i a as ha has
      cases h
      simp at hf
      rcases hf with rfl | hf
      · exact ⟨x, ha⟩
      · exact folderAll_ok has f hf
    · contradiction

end Formal.Agent.Box
