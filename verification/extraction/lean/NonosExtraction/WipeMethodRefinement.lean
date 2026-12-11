/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which reset a function is wiped with when it changes hands, on the extracted
code of `src/hardware/broker/claim/wipe/method_rule.rs`.

Before a device passes from one claimant to the next its state is reset, so
nothing the last one left in it reaches the next. The theorems: `offers` reads
Function Level Reset from Device Capabilities bit 28, the Advanced Features
FLR from AF capabilities bit 1, and a usable D3hot cycle from PMCSR
No_Soft_Reset (bit 3) being clear, and reads nothing from a capability the
function lacks; `method` prefers FLR, then AF FLR, then the D3hot cycle, and
gives no method only when the function offers none of them.
-/

import NonosExtraction.ModHardwareBrokerClaimWipeMethodRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_claim_wipe_method_rule

set_option linter.hashCommand false

namespace NonosExtraction.WipeMethod

open hardware.broker.claim.wipe.method_rule

private theorem bit32 (c s : Std.U32) (k : Nat) (hs : s.val = 2 ^ k) :
    (c &&& s != 0#u32) = c.val.testBit k := by
  have h : (c &&& s).val = (c.val.testBit k).toNat * 2 ^ k := by
    rw [UScalar.val_and, hs, Nat.and_two_pow]
  cases hb : c.val.testBit k <;> rw [hb] at h
  · have e : c &&& s = 0#u32 := UScalar.eq_of_val_eq (by rw [h]; simp)
    simp [e]
  · have e : c &&& s ≠ 0#u32 := fun e => by have := congrArg UScalar.val e; simp_all
    simp [e]

private theorem bit8 (c s : Std.U8) (k : Nat) (hs : s.val = 2 ^ k) :
    (c &&& s != 0#u8) = c.val.testBit k := by
  have h : (c &&& s).val = (c.val.testBit k).toNat * 2 ^ k := by
    rw [UScalar.val_and, hs, Nat.and_two_pow]
  cases hb : c.val.testBit k <;> rw [hb] at h
  · have e : c &&& s = 0#u8 := UScalar.eq_of_val_eq (by rw [h]; simp)
    simp [e]
  · have e : c &&& s ≠ 0#u8 := fun e => by have := congrArg UScalar.val e; simp_all
    simp [e]

private theorem bit16z (c s : Std.U16) (k : Nat) (hs : s.val = 2 ^ k) :
    (c &&& s = 0#u16) ↔ c.val.testBit k = false := by
  have h : (c &&& s).val = (c.val.testBit k).toNat * 2 ^ k := by
    rw [UScalar.val_and, hs, Nat.and_two_pow]
  constructor
  · intro e; have := congrArg UScalar.val e; rw [h] at this
    cases hb : c.val.testBit k <;> simp_all
  · intro hb; apply UScalar.eq_of_val_eq; rw [h, hb]; simp

/-- **What a function offers is read from the right bits.** -/
theorem offers_reads (devcap : Option Std.U32) (af : Option Std.U8) (pmcsr : Option Std.U16) :
    hardware.broker.claim.wipe.method_rule.offers devcap af pmcsr = ok {
      flr := (match devcap with | some c => c.val.testBit 28 | none => false),
      af_flr := (match af with | some c => c.val.testBit 1 | none => false),
      soft_reset_d3 := (match pmcsr with | some p => !p.val.testBit 3 | none => false) } := by
  have hf : hardware.broker.claim.wipe.bits_rule.FLR_CAP = ok ⟨BitVec.ofNat 32 (2 ^ 28)⟩ := by
    unfold hardware.broker.claim.wipe.bits_rule.FLR_CAP; rfl
  have hn : hardware.broker.claim.wipe.bits_rule.NO_SOFT_RESET = ok 8#u16 := by
    unfold hardware.broker.claim.wipe.bits_rule.NO_SOFT_RESET; rfl
  have ha : hardware.broker.claim.wipe.bits_rule.AF_FLR_CAP = 2#u8 := by
    unfold hardware.broker.claim.wipe.bits_rule.AF_FLR_CAP; rfl
  have b28 : ∀ c : Std.U32, (c &&& ⟨BitVec.ofNat 32 (2 ^ 28)⟩ != 0#u32) = c.val.testBit 28 :=
    fun c => bit32 c _ 28 rfl
  have b1 : ∀ c : Std.U8, (c &&& 2#u8 != 0#u8) = c.val.testBit 1 := fun c => bit8 c _ 1 rfl
  have b3 : ∀ c : Std.U16, (c &&& 8#u16 = 0#u16) ↔ c.val.testBit 3 = false :=
    fun c => bit16z c _ 3 rfl
  unfold hardware.broker.claim.wipe.method_rule.offers
  cases devcap <;> cases af <;> cases pmcsr <;>
    simp only [hf, hn, ha, lift, bind_tc_ok] <;>
    (try split) <;> (try split) <;> (try split) <;> simp_all

/-- **No method only when nothing is offered; FLR first.** -/
theorem method_prefers (o : Offers) :
    hardware.broker.claim.wipe.method_rule.method o =
      ok (if o.flr then some .Flr else if o.af_flr then some .AfFlr
        else if o.soft_reset_d3 then some .PmCycle else none) := by
  unfold hardware.broker.claim.wipe.method_rule.method
  split_ifs <;> rfl

#print axioms NonosExtraction.WipeMethod.offers_reads
#print axioms NonosExtraction.WipeMethod.method_prefers

end NonosExtraction.WipeMethod
