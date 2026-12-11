/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which VMware backdoor calls the kernel lets through, on the extracted code of
`src/arch/x86_64/hypervisor/backdoor_rule.rs`.

`call_allowed` is the only gate between a guest driver and the host backdoor
port. The theorem: it allows exactly GETVERSION (10), ABSPOINTER_STATUS (40),
ABSPOINTER_DATA (39) asking for 1 to 4 words, and ABSPOINTER_COMMAND (41) with
one of the four pointer-mode arguments. Every other command, among them the
RPC channel that carries data between guest and host, is refused.
-/

import NonosExtraction.ModArchX8664HypervisorBackdoorRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_hypervisor_backdoor_rule

set_option linter.hashCommand false

namespace NonosExtraction.BackdoorCall

/-- The calls the rule admits, as numbers. -/
def Allowed (cmd arg : Nat) : Prop :=
  cmd = 10 ∨ cmd = 40 ∨ (cmd = 39 ∧ 1 ≤ arg ∧ arg ≤ 4) ∨
    (cmd = 41 ∧ (arg = 1161905490 ∨ arg = 245 ∨ arg = 1279611474 ∨ arg = 1396851026))

instance (cmd arg : Nat) : Decidable (Allowed cmd arg) := by unfold Allowed; infer_instance

/-- **The backdoor admits exactly the pointer calls.** -/
theorem call_allowed_is_the_rule (cmd arg : Std.U32) :
    arch.x86_64.hypervisor.backdoor_rule.call_allowed cmd arg =
      ok (decide (Allowed cmd.val arg.val)) := by
  unfold arch.x86_64.hypervisor.backdoor_rule.call_allowed
  split <;> (try split)
  all_goals (first | rfl | skip)
  · rename_i h
    have h1 := (UScalar.le_equiv 1#u32 arg).1 h
    have e : (arch.x86_64.hypervisor.backdoor_rule.ABSPOINTER_DATA_MAX).val = 4 := by
      unfold arch.x86_64.hypervisor.backdoor_rule.ABSPOINTER_DATA_MAX; rfl
    have e39 : (39#32#uscalar : Std.U32).val = 39 := rfl
    simp only [e39, Allowed]
    simp only [show (1#u32 : Std.U32).val = 1 from rfl] at h1
    congr 1
    apply decide_eq_decide.2
    rw [UScalar.le_equiv, e]
    constructor
    · intro h2; exact Or.inr (Or.inr (Or.inl ⟨trivial, h1, h2⟩))
    · intro h2; omega
  · rename_i h
    have h1 : ¬ 1 ≤ arg.val := fun e => h ((UScalar.le_equiv 1#u32 arg).2 e)
    have e39 : (39#32#uscalar : Std.U32).val = 39 := rfl
    simp only [e39, Allowed]
    congr 1
    symm; apply decide_eq_false; omega
  · rename_i n1 n2 n3 n4
    have v1 : arg.val ≠ 1161905490 := fun e => n1 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v2 : arg.val ≠ 245 := fun e => n2 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v3 : arg.val ≠ 1279611474 := fun e => n3 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v4 : arg.val ≠ 1396851026 := fun e => n4 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have e41 : (41#32#uscalar : Std.U32).val = 41 := rfl
    simp only [e41, Allowed]
    congr 1
    symm; apply decide_eq_false; omega
  · rename_i n1 n2 n3 n4
    have v1 : cmd.val ≠ 10 := fun e => n1 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v2 : cmd.val ≠ 40 := fun e => n2 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v3 : cmd.val ≠ 39 := fun e => n3 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v4 : cmd.val ≠ 41 := fun e => n4 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    simp only [Allowed]
    congr 1
    symm; apply decide_eq_false; omega

#print axioms NonosExtraction.BackdoorCall.call_allowed_is_the_rule

end NonosExtraction.BackdoorCall
