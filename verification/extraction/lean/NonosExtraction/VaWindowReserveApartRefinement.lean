/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Reserving keeps the window sorted and apart**, on the extracted
`VaWindow::reserve` of `src/hardware/broker/va_window.rs`.
`reserve_apart_spec`: when the free ranges are apart and end below `top`,
they are apart and end below `top` after any call. `apart_eraseIdx`:
removing a range keeps runs apart. `apart_set_start`: moving the start of
a range up, below its end, keeps runs apart.
-/

import NonosExtraction.VaWindowReserveRefinement
import NonosExtraction.RunApartListRefinement
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_va_window
namespace NonosExtraction.IovaHoles

theorem apart_eraseIdx (l : List Run) (i : Nat) (h : Apart l) : Apart (l.eraseIdx i) :=
  ⟨fun x hx => h.1 x (List.mem_of_mem_eraseIdx hx), h.2.sublist (List.eraseIdx_sublist l i)⟩

theorem apart_set_start (l : List Run) (i : Nat) (a s e : Std.U64) (h : Apart l)
    (hi : l[i]? = some (a, e)) (has : a.val ≤ s.val) (hse : s.val < e.val) :
    Apart (l.set i (s, e)) := by
  obtain ⟨hil, hg⟩ := List.getElem?_eq_some_iff.1 hi
  have hl : l = l.take i ++ (a, e) :: l.drop (i + 1) := by
    rw [← hg, ← List.drop_eq_getElem_cons hil, List.take_append_drop]
  rw [List.set_eq_take_append_cons_drop, if_pos hil]
  rw [hl] at h
  obtain ⟨hA, hB, hX⟩ := (apart_append _ _).1 h
  have hB' := (apart_append [(a, e)] _).1 hB
  refine apart_mid _ _ (s, e) hA hB'.2.1 hse (fun x hx => ?_) (fun y hy => hB'.2.2 (a, e) (by simp) y hy)
  have := hX x hx (a, e) (by simp); dsimp only at this ⊢; omega

theorem reserve_apart_spec (w : hardware.broker.va_window.VaWindow) (bytes : Std.U64)
    (hA : Apart w.free.val) (hbelow : ∀ h ∈ w.free.val, h.2.val < w.top.val) :
    w.reserve bytes ⦃ r => Apart r.2.free.val ∧ ∀ h ∈ r.2.free.val, h.2.val < r.2.top.val ⦄ := by
  apply WP.spec_mono (reserve_spec w bytes fun h hh => Nat.le_of_lt (hA.1 h hh))
  rintro ⟨o, w'⟩ hr
  cases o with
  | none => obtain ⟨rfl, -⟩ := hr; exact ⟨hA, hbelow⟩
  | some a =>
    obtain ⟨-, -, -, ⟨i, e, hg, hfit, -, htop, hfree⟩ | ⟨-, ha, htop, -, hfree⟩⟩ := hr
    · dsimp only at htop hfree ⊢
      rw [htop]
      have hmem : (a, e) ∈ w.free.val := List.mem_of_getElem? hg
      split_ifs at hfree with hae
      · rw [hfree]
        exact ⟨apart_eraseIdx _ _ hA, fun h hh => hbelow h (List.mem_of_mem_eraseIdx hh)⟩
      · obtain ⟨s, hs, hf⟩ := hfree
        rw [hf]
        refine ⟨apart_set_start _ _ a s e hA hg (by omega) (by omega), fun h hh => ?_⟩
        rcases List.mem_or_eq_of_mem_set hh with hh | rfl
        · exact hbelow h hh
        · exact hbelow (a, e) hmem
    · dsimp only at htop hfree ⊢
      rw [hfree]
      subst ha
      exact ⟨hA, fun h hh => by have := hbelow h hh; omega⟩

#print axioms apart_eraseIdx
#print axioms apart_set_start
#print axioms reserve_apart_spec

end NonosExtraction.IovaHoles
