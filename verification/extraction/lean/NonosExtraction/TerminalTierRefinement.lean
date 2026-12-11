/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**The terminal tier parser never fails.** `tier::parse` reads a word from
the terminal of the Linux capsule: it strips trailing NULs, answers tier 0 for
an empty word, and otherwise searches the 20-entry `TIERS` table with
`find`, which recurses at most 20 times and compares 13 bytes with `names`.
Each of the four returns normally on every input (`names_ok`, `find_ok`,
`parse_loop_ok`, `parse_ok`): no index leaves its slice, no counter
overflows, and `find` stops.
-/

import NonosExtraction.ModUserspaceCapsuleLinuxTerminalTier.Funs
import NonosExtraction.Std.Tactic

open Aeneas Aeneas.Std Result
open nonos_m_userspace_capsule_linux_terminal_tier

set_option linter.hashCommand false

namespace NonosExtraction.TerminalTier

theorem names_loop_ok (entry : Std.Array Std.U8 13#usize) (word : Slice Std.U8) (j : Std.Usize)
    (same : Bool) (hj : j.val ≤ 13) :
    userspace.capsule_linux.terminal.tier.names_loop entry word j same ⦃ _ => True ⦄ := by
  unfold userspace.capsule_linux.terminal.tier.names_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Std.Usize × Bool) => 13 - st.1.val)
    (inv := fun (st : Std.Usize × Bool) => st.1.val ≤ 13)
  · rintro ⟨j, s⟩ hj
    simp only at hj
    unfold userspace.capsule_linux.terminal.tier.names_loop.body
    simp only [userspace.capsule_linux.terminal.tier.LONGEST]
    split
    · rename_i hlt
      have hl : j.val < 13 := by scalar_tac
      split
      · step*
        split <;> step*
      · simp only [bind_tc_ok]
        step*
        split <;> step*
    · simp
  · exact hj

/-- **`names` returns on every input.** -/
theorem names_ok (entry : Std.Array Std.U8 13#usize) (word : Slice Std.U8) :
    userspace.capsule_linux.terminal.tier.names entry word ⦃ _ => True ⦄ := by
  unfold userspace.capsule_linux.terminal.tier.names
  simp only [userspace.capsule_linux.terminal.tier.LONGEST]
  split
  · simp
  · exact names_loop_ok entry word 0#usize true (by simp)

/-- **`find` returns on every input**: it recurses at most 20 times. -/
theorem find_ok (word : Slice Std.U8) : ∀ (n : Nat) (i : Std.Usize), 20 - i.val ≤ n →
    userspace.capsule_linux.terminal.tier.find word i ⦃ _ => True ⦄ := by
  intro n
  induction n with
  | zero =>
    intro i hi
    unfold userspace.capsule_linux.terminal.tier.find
    simp only [lift, bind_tc_ok, Array.to_slice]
    have : (20 : Nat) ≤ i.val := by omega
    split
    · simp
    · rename_i h; simp_all
  | succ n ih =>
    intro i hi
    unfold userspace.capsule_linux.terminal.tier.find
    simp only [lift, bind_tc_ok, Array.to_slice]
    split
    · simp
    · rename_i h
      step*
      step with names_ok a word
      split
      · step*
      · have hl : i.val < 20 := by simp_all; scalar_tac
        step*

/-- **`parse_loop` returns on every input.** -/
theorem parse_loop_ok (word : Slice Std.U8) (e : Std.Usize) (he : e.val ≤ word.length) :
    userspace.capsule_linux.terminal.tier.parse_loop word e ⦃ r => r.val ≤ word.length ⦄ := by
  unfold userspace.capsule_linux.terminal.tier.parse_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Std.Usize) => st.val)
    (inv := fun (st : Std.Usize) => st.val ≤ word.length)
  · intro e he
    unfold userspace.capsule_linux.terminal.tier.parse_loop.body
    step*
  · exact he

/-- **`parse` returns on every input.** -/
theorem parse_ok (word : Slice Std.U8) :
    userspace.capsule_linux.terminal.tier.parse word ⦃ _ => True ⦄ := by
  unfold userspace.capsule_linux.terminal.tier.parse
  step with parse_loop_ok word (Slice.len word) (by simp)
  step*
  exact find_ok _ 20 0#usize (by simp)

#print axioms names_ok
#print axioms find_ok
#print axioms parse_loop_ok
#print axioms parse_ok

end NonosExtraction.TerminalTier
