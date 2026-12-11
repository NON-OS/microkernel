/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Whether the ACS of a PCIe function redirects what it must, on the extracted code of
`src/hardware/broker/confine/acs_rule.rs`.

Access Control Services stop a device reaching a peer without going up through
the IOMMU. The broker confines a device only when every port on its path
redirects the controls it needs. The theorem: `redirects` is false for a
function with no ACS capability, and otherwise true exactly when every needed
control the capability offers is on in the control word. A needed control the
capability does not offer is hard-wired and not asked for. It never fails.
-/

import NonosExtraction.ModHardwareBrokerConfineAcsRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_acs_rule

set_option linter.hashCommand false

namespace NonosExtraction.AcsRedirects

private theorem and_eq_iff (a b : Std.U16) :
    (a &&& b = b) ↔ ∀ i, b.val.testBit i = true → a.val.testBit i = true := by
  constructor
  · intro h i hb
    have := congrArg (fun x : Std.U16 => x.val.testBit i) h
    simp only [UScalar.val_and, Nat.testBit_and] at this
    rw [hb] at this; simpa using this
  · intro h
    apply UScalar.eq_of_val_eq
    apply Nat.eq_of_testBit_eq; intro i
    rw [UScalar.val_and, Nat.testBit_and]
    cases hb : b.val.testBit i
    · simp
    · simp [h i hb]

/-- Every needed control the capability offers is on. -/
def Redirects (needed cap ctrl : Std.U16) : Prop :=
  ∀ i, i < 16 → needed.val.testBit i = true → cap.val.testBit i = true → ctrl.val.testBit i = true

instance (needed cap ctrl : Std.U16) : Decidable (Redirects needed cap ctrl) :=
  Nat.decidableBallLT 16 _

/-- **Redirected exactly when every offered needed control is on.** -/
theorem redirects_is_the_rule (acs : Option (Std.U16 × Std.U16)) (needed : Std.U16) :
    hardware.broker.confine.acs_rule.redirects acs needed =
      ok (match acs with
        | none => false
        | some (cap, ctrl) => decide (Redirects needed cap ctrl)) := by
  unfold hardware.broker.confine.acs_rule.redirects
  cases acs with
  | none => rfl
  | some p =>
    obtain ⟨cap, ctrl⟩ := p
    show (ok (decide (ctrl &&& (needed &&& cap) = needed &&& cap)) : Result Bool) = _
    congr 1
    apply decide_eq_decide.2
    rw [and_eq_iff, Redirects]
    constructor
    · intro h i _ hn hc
      apply h i
      rw [UScalar.val_and, Nat.testBit_and, hn, hc]; rfl
    · intro h i hb
      rw [UScalar.val_and, Nat.testBit_and] at hb
      simp only [Bool.and_eq_true] at hb
      have hi : i < 16 := by
        apply Classical.byContradiction; intro hge
        have := Nat.testBit_eq_false_of_lt (Nat.lt_of_lt_of_le needed.bv.isLt
          (Nat.pow_le_pow_right (by decide) (Nat.le_of_not_lt hge)) : needed.val < 2 ^ i)
        rw [this] at hb; exact absurd hb.1 (by simp)
      exact h i hi hb.1 hb.2

#print axioms NonosExtraction.AcsRedirects.redirects_is_the_rule

end NonosExtraction.AcsRedirects
