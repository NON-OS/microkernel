/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


The byte arithmetic under the scalar guard `sc_ge` (ScGeRefinement.lean):
`sign_bit`, the i32 `(d >> 8) & 1` of a difference of two bytes less a
borrow is its sign; `hcast_val`, a byte cast to i32 keeps its value; `Inv`,
the invariant of the loop.
-/

import NonosExtraction.ModCryptoAsymmetricEd25519ScalarOps.Funs
import Formal.Crypto.Ed25519Verify.Scalar

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_crypto_asymmetric_ed25519_scalar_ops

set_option linter.hashCommand false

namespace NonosExtraction.ScGe

open Formal.Crypto.Ed25519Verify

def nums (a : Array Std.U8 32#usize) : List Nat := a.val.map (·.val)

/-- `(d >> 8) & 1` on an i32 in [-256, 255] is the sign bit of `d`. -/
theorem sign_bit (x : BitVec 32) (h1 : -256 ≤ x.toInt) (h2 : x.toInt ≤ 255) :
    (x.sshiftRight 8 &&& 1#32).toNat = if x.toInt < 0 then 1 else 0 := by
  have hs : (x.sshiftRight 8).toInt = x.toInt / 256 := by
    rw [BitVec.toInt_sshiftRight, Int.shiftRight_eq_div_pow]; rfl
  have hc := BitVec.toInt_eq_toNat_cond (x.sshiftRight 8)
  have hl := (x.sshiftRight 8).isLt
  rw [BitVec.toNat_and, show (1#32).toNat = 1 from rfl, Nat.and_one_is_mod]
  split <;> split at hc <;> omega

/-- A byte cast to i32 keeps its value. -/
theorem hcast_val (x : Std.U8) : (UScalar.hcast .I32 x).val = (x.val : Int) := by
  have hl : x.bv.toNat < 256 := x.bv.isLt
  have hc := BitVec.toInt_eq_toNat_cond (x.bv.zeroExtend 32)
  simp only [BitVec.toNat_setWidth, BitVec.truncate_eq_setWidth] at hc
  have : x.bv.toNat % 2 ^ 32 = x.bv.toNat := Nat.mod_eq_of_lt (by omega)
  simp only [UScalar.hcast, IScalar.val, UScalar.val, IScalarTy.numBits]
  simp only [this] at hc
  rw [show BitVec.zeroExtend 32 x.bv = BitVec.setWidth 32 x.bv from rfl, hc]
  rw [if_pos (by omega)]

/-- After the bytes before `start`: the borrow so far, and what the model
    borrow over the rest gives from it is the whole answer. -/
def Inv (a b : Array Std.U8 32#usize) (st : core.ops.range.Range Std.Usize × Std.I32) : Prop :=
  st.1.end.val = 32 ∧ st.1.start.val ≤ 32 ∧ (st.2.val = 0 ∨ st.2.val = 1) ∧
  borrow ((nums a).drop st.1.start.val) ((nums b).drop st.1.start.val) st.2.val.toNat =
    borrow (nums a) (nums b) 0

end NonosExtraction.ScGe
