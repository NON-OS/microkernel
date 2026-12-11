/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Who takes the panic path, on the extracted code of `src/boot/panic/stage.rs`.

A panicking CPU swaps its claim into one shared word, `word stage cpu`: the
stage in the low byte and the owning CPU above it. `next` reads what the swap
found. The theorem: `next` takes the full path exactly when the word was idle;
it goes on to the wipe exactly when the path was at the stopping stage and this
CPU owns it, and straight to the wipe without signalling again exactly when it
was at the signalling stage and this CPU owns it; in every other case it parks,
so no second CPU wipes or prints.
-/

import NonosExtraction.ModBootPanicStage.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_boot_panic_stage

set_option linter.hashCommand false

namespace NonosExtraction.PanicStage

/-- What a panicking CPU does next, from the word its claim found. -/
def nextModel (found me : Nat) : boot.panic.stage.Next :=
  if found % 256 = 0 then .Full
  else if found % 256 = 1 ∧ found / 256 = me then .Wipe
  else if found % 256 = 3 ∧ found / 256 = me then .WipeOnly
  else .Park

/-- **Only the idle word starts the path; only its owner wipes.** -/
theorem next_is_the_rule (found me : Std.U64) :
    boot.panic.stage.next found me = ok (nextModel found.val me.val) := by
  have hlow : (found &&& 255#u64).val = found.val % 256 := Bits.land_low_mask found _ 8 rfl
  obtain ⟨o, ho, hov, -⟩ := WP.spec_imp_exists
    (U64.ShiftRight_IScalar_spec found 8#i32 (by decide) (by decide))
  rw [show (8#i32 : Std.I32).toNat = 8 from rfl, Nat.shiftRight_eq_div_pow] at hov
  unfold boot.panic.stage.next
  simp only [lift, bind_tc_ok, ho]
  split
  · rename_i h
    have : found.val % 256 = 0 := by rw [← hlow, h]; rfl
    simp [nextModel, this]
  · rename_i h
    have h1 : found.val % 256 = 1 := by rw [← hlow, h]; rfl
    by_cases he : o = me
    · have : found.val / 256 = me.val := by rw [← he, hov]
      simp [nextModel, h1, he, this]
    · have : found.val / 256 ≠ me.val := fun e =>
        he (UScalar.eq_of_val_eq (by rw [hov]; exact e))
      simp [nextModel, h1, he, this]
  · rename_i h
    have h3 : found.val % 256 = 3 := by rw [← hlow, h]; rfl
    by_cases he : o = me
    · have : found.val / 256 = me.val := by rw [← he, hov]
      simp [nextModel, h3, he, this]
    · have : found.val / 256 ≠ me.val := fun e =>
        he (UScalar.eq_of_val_eq (by rw [hov]; exact e))
      simp [nextModel, h3, he, this]
  · rename_i n0 n1 n3
    have v0 : found.val % 256 ≠ 0 := fun e => n0 (UScalar.eq_of_val_eq (by rw [hlow, e]; rfl))
    have v1 : found.val % 256 ≠ 1 := fun e => n1 (UScalar.eq_of_val_eq (by rw [hlow, e]; rfl))
    have v3 : found.val % 256 ≠ 3 := fun e => n3 (UScalar.eq_of_val_eq (by rw [hlow, e]; rfl))
    simp [nextModel, v0, v1, v3]

#print axioms NonosExtraction.PanicStage.next_is_the_rule

end NonosExtraction.PanicStage
