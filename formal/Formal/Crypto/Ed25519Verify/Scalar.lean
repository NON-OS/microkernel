/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The scalar guard of the kernel Ed25519 verifier (Ed25519Verify.lean): `sc_ge`
of src/crypto/asymmetric/ed25519/scalar/ops.rs over 32 little-endian bytes,
and the group order L of scalar/constants.rs.

- borrow_spec, scGe_iff: the borrow loop of `sc_ge` is the integer
  comparison `le b ≤ le a`;
- le_Lbytes: the bytes of L are the number L.
-/

namespace Formal.Crypto.Ed25519Verify

/-- Little-endian bytes as a number. -/
def le : List Nat → Nat
  | [] => 0
  | x :: xs => x + 256 * le xs

/-- The loop of `sc_ge`: `diff = a[i] - b[i] - borrow`, the next borrow
`(diff >> 8) & 1`, which is 1 exactly when `diff` is negative (diff lies in
[-256, 255]). -/
def borrow : List Nat → List Nat → Nat → Nat
  | a :: as, c :: cs, b => borrow as cs (if (a : Int) - c - b < 0 then 1 else 0)
  | _, _, b => b

def scGe (a b : List Nat) : Bool := borrow a b 0 == 0

def Bytes (xs : List Nat) : Prop := ∀ x ∈ xs, x < 256

theorem borrow_spec : ∀ (a c : List Nat) (b : Nat), a.length = c.length → Bytes a → Bytes c → b ≤ 1 →
    (borrow a c b = 0 ↔ le c + b ≤ le a)
  | [], [], b, _, _, _, hb => by simp [borrow, le]
  | x :: xs, y :: ys, b, hl, ha, hc, hb => by
    simp only [borrow, le]
    have hx := ha x (by simp)
    have hy := hc y (by simp)
    have ih := borrow_spec xs ys (if (x : Int) - y - b < 0 then 1 else 0) (by simpa using hl)
      (fun z hz => ha z (by simp [hz])) (fun z hz => hc z (by simp [hz])) (by split <;> omega)
    rw [ih]
    split <;> omega
  | [], _ :: _, _, hl, _, _, _ => by simp at hl
  | _ :: _, [], _, hl, _, _, _ => by simp at hl

theorem scGe_iff (a b : List Nat) (hl : a.length = b.length) (ha : Bytes a) (hb : Bytes b) :
    scGe a b = true ↔ le b ≤ le a := by
  simp [scGe]
  have := borrow_spec a b 0 hl ha hb (by omega)
  simpa using this

/-- `L` of scalar/constants.rs, little-endian. -/
def Lbytes : List Nat :=
  [0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
   0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10]

def L : Nat := 2 ^ 252 + 27742317777372353535851937790883648493

theorem le_Lbytes : le Lbytes = L := by decide

theorem Lbytes_bytes : Bytes Lbytes := by simp [Bytes, Lbytes]

end Formal.Crypto.Ed25519Verify
