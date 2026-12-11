/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`MkCapGrant` and `MkCapRevoke` decided in one place, on the extracted code of
`src/syscall/microkernel/capability/decide.rs` and the `grant_rule.rs` it
calls.

`sys_cap_grant` and `sys_cap_revoke` read the word of the caller, the target
envelope and the group facts, and apply the change `decide` returns through
`process::caps::grant` and `revoke`. The theorems:

- a grant goes through only when the caller and the target both exist, the
  caller holds Admin, and every granted bit is one the caller holds and one
  inside the envelope of the target; then the change is exactly that grant;
- a revoke goes through exactly under the revoke rule: the process of one, or
  Admin and init, or Admin and the parent of an unprotected target; then the
  change is exactly that revoke;
- `decide` never fails.

With `CapsRule.grant_adds_exactly`, the new set of a granted group is its old set
and bits the caller held and the envelope admits: authority comes from
authority. The facts themselves are read by the handler outside this function
and are trusted here.
-/

import NonosExtraction.ModSyscallMicrokernelCapabilityDecide.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_syscall_microkernel_capability_decide

set_option linter.hashCommand false

namespace NonosExtraction.CapDecide

private theorem and_eq_iff (a b : Std.U64) :
    (a &&& b = b) ↔ ∀ i, b.val.testBit i = true → a.val.testBit i = true := by
  constructor
  · intro h i hb
    have := congrArg (fun x : Std.U64 => x.val.testBit i) h
    simp only [UScalar.val_and, Nat.testBit_and] at this
    rw [hb] at this; simpa using this
  · intro h
    apply UScalar.eq_of_val_eq
    apply Nat.eq_of_testBit_eq; intro i
    rw [UScalar.val_and, Nat.testBit_and]
    cases hb : b.val.testBit i
    · simp
    · simp [h i hb]

/-- **A grant gives only what the caller holds and the envelope admits.** -/
theorem grant_needs_authority (held env admin mask : Std.U64)
    (c : process.caps.rule.Change)
    (h : syscall.microkernel.capability.decide.decide
      (.Grant (some held) (some env) mask) admin = ok (some c)) :
    c = .Grant mask ∧ held &&& admin ≠ 0#u64 ∧
      ∀ i, mask.val.testBit i = true → held.val.testBit i = true ∧
        (env.val.testBit i = true) := by
  simp only [syscall.microkernel.capability.decide.decide,
    syscall.microkernel.capability.grant_rule.grant_decision,
    syscall.microkernel.capability.grant_rule.may_grant,
    syscall.microkernel.capability.grant_rule.within_envelope, lift, bind_tc_ok] at h
  by_cases ha : held &&& admin = 0#u64
  · simp [ha] at h
  · by_cases hm : held &&& mask = mask
    · by_cases he : mask &&& ~~~env = 0#u64
      · simp [ha, hm, he] at h
        refine ⟨h.symm, ha, fun i hi => ⟨(and_eq_iff held mask).1 hm i hi, ?_⟩⟩
        have := congrArg (fun x : Std.U64 => x.val.testBit i) he
        simp only [UScalar.val_and, Nat.testBit_and, hi, Bool.true_and,
          Bits.testBit_val_not] at this
        have hlt : i < 64 := by
          by_contra hge
          have := Nat.testBit_eq_false_of_lt (Nat.lt_of_lt_of_le mask.bv.isLt
            (Nat.pow_le_pow_right (by decide) (Nat.le_of_not_lt hge)) : mask.val < 2 ^ i)
          rw [this] at hi; cases hi
        have hz : (0#u64 : Std.U64).val.testBit i = false := by simp
        rw [hz] at this
        simpa [hlt, UScalarTy.numBits] using this
      · simp [ha, hm, he] at h
    · simp [ha, hm] at h

/-- A grant with no Admin, or for a missing caller or target, is refused. -/
theorem grant_refused_without_admin (held env admin mask : Std.U64)
    (ha : held &&& admin = 0#u64) :
    syscall.microkernel.capability.decide.decide (.Grant (some held) (some env) mask) admin =
      ok none := by
  simp [syscall.microkernel.capability.decide.decide,
    syscall.microkernel.capability.grant_rule.grant_decision,
    syscall.microkernel.capability.grant_rule.may_grant, lift, ha]

theorem grant_refused_when_missing (held env : Option Std.U64) (admin mask : Std.U64)
    (h : held = none ∨ env = none) :
    syscall.microkernel.capability.decide.decide (.Grant held env mask) admin = ok none := by
  rcases h with h | h <;> subst h
  · simp [syscall.microkernel.capability.decide.decide,
      syscall.microkernel.capability.grant_rule.grant_decision]
  · cases held <;> simp [syscall.microkernel.capability.decide.decide,
      syscall.microkernel.capability.grant_rule.grant_decision]

/-- **A revoke goes through exactly under the revoke rule.** -/
theorem revoke_is_the_rule (f : syscall.microkernel.capability.decide.RevokeFacts)
    (admin mask : Std.U64) :
    syscall.microkernel.capability.decide.decide (.Revoke f mask) admin =
      ok (if f.same_process ∨ (f.caller_held &&& admin = admin ∧
            (if f.target_protected then f.caller_is_init = true
             else f.caller_is_init = true ∨ f.caller_is_parent = true))
          then some (.Revoke mask) else none) := by
  simp only [syscall.microkernel.capability.decide.decide,
    syscall.microkernel.capability.grant_rule.may_revoke,
    syscall.microkernel.capability.grant_rule.revoke_decision, lift, bind_tc_ok]
  cases f.same_process <;> cases f.target_protected <;> cases f.caller_is_init <;>
    cases f.caller_is_parent <;> by_cases hA : f.caller_held &&& admin = admin <;> simp [hA]

/-- `decide` never fails. -/
theorem decide_never_fails (call : syscall.microkernel.capability.decide.CapCall)
    (admin : Std.U64) :
    ∃ r, syscall.microkernel.capability.decide.decide call admin = ok r := by
  cases call with
  | Grant held env mask =>
    cases held with
    | none => exact ⟨none, grant_refused_when_missing none env admin mask (Or.inl rfl)⟩
    | some h0 =>
      cases env with
      | none => exact ⟨none, grant_refused_when_missing (some h0) none admin mask (Or.inr rfl)⟩
      | some e =>
        by_cases ha : h0 &&& admin = 0#u64
        · exact ⟨none, grant_refused_without_admin h0 e admin mask ha⟩
        · by_cases h1 : h0 &&& mask = mask <;> by_cases h2 : mask &&& ~~~e = 0#u64 <;>
            simp [syscall.microkernel.capability.decide.decide,
              syscall.microkernel.capability.grant_rule.grant_decision,
              syscall.microkernel.capability.grant_rule.may_grant,
              syscall.microkernel.capability.grant_rule.within_envelope, lift, h1, h2] <;>
            split <;> simp
  | Revoke f mask => exact ⟨_, revoke_is_the_rule f admin mask⟩

#print axioms NonosExtraction.CapDecide.grant_needs_authority
#print axioms NonosExtraction.CapDecide.grant_refused_without_admin
#print axioms NonosExtraction.CapDecide.grant_refused_when_missing
#print axioms NonosExtraction.CapDecide.revoke_is_the_rule
#print axioms NonosExtraction.CapDecide.decide_never_fails

end NonosExtraction.CapDecide
