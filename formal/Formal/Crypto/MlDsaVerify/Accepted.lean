/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

A signature the ML-DSA-65 model accepts (MlDsaVerify.lean): z all zero
(u = GAMMA1, the bytes 0 0 8 0 128 per group), no hints, and a hash that
gives c back. The statements of MlDsaVerify.lean are not empty.
-/
import Formal.Crypto.MlDsaVerify

namespace Formal.Crypto.MlDsaVerify
open Formal.Crypto.MlDsaHint

def grp : List Nat := [0, 0, 8, 0, 128]

theorem zdec_grp : ∀ n, zdec (List.replicate n grp).flatten = List.replicate (2 * n) (2 ^ 19)
  | 0 => rfl
  | n + 1 => by
    rw [List.replicate_succ, List.flatten_cons]
    show zdec (0 :: 0 :: 8 :: 0 :: 128 :: (List.replicate n grp).flatten) = _
    simp only [zdec]
    rw [zdec_grp n, show 2 * (n + 1) = 2 * n + 1 + 1 by omega]
    simp [unpack, List.replicate_succ]

theorem len_grp : ∀ n, (List.replicate n grp).flatten.length = 5 * n
  | 0 => rfl
  | n + 1 => by rw [List.replicate_succ, List.flatten_cons, List.length_append, len_grp n]; simp [grp]; omega

/-- Not empty: z all zero (u = GAMMA1, the bytes 0 0 8 0 128 per group), no
hints, and a hash that gives c back, accept. -/
theorem a_signature_is_accepted :
    ∃ (w1hash : List Nat → List Nat → List Nat → List (List Nat) → List Nat → List Nat) (sig : List Nat),
      Bytes sig ∧ verify w1hash [] [] sig = true := by
  let A := List.replicate 48 0
  let g := (List.replicate 640 grp).flatten
  let C := List.replicate 61 0
  have lg : g.length = 3200 := len_grp 640
  refine ⟨fun _ _ _ _ _ => A, A ++ (g ++ C), ?_, ?_⟩
  · intro x hx
    simp only [List.mem_append, A, C, List.mem_replicate] at hx
    rcases hx with h | h | h
    · omega
    · obtain ⟨l, hl, hxl⟩ := List.mem_flatten.mp h
      rw [(List.mem_replicate.mp hl).2] at hxl
      simp [grp] at hxl
      omega
    · omega
  · have t1 : (A ++ (g ++ C)).take 48 = A := List.take_left' (by simp [A])
    have d1 : (A ++ (g ++ C)).drop 48 = g ++ C := List.drop_left' (by simp [A])
    have d2 : (A ++ (g ++ C)).drop 3248 = C := by
      rw [← List.append_assoc]; exact List.drop_left' (by simp [A, lg])
    have d3 : (A ++ (g ++ C)).drop 3303 = List.replicate 6 0 := by
      rw [show 3303 = 3248 + 55 by rfl, ← List.drop_drop, d2]; simp [C, List.drop_replicate]
    have ln : (A ++ (g ++ C)).length = 3309 := by simp [A, C, lg]
    unfold verify
    rw [if_neg (by omega), t1, d1, List.take_left' lg, d2, d3, zdec_grp]
    have hc : C.take 55 = List.replicate 55 0 := by simp [C, List.take_replicate]
    rw [hc]
    have hr : rows (List.replicate 55 0) (List.replicate 6 0) 0 = some (List.replicate 6 []) := by decide
    rw [hr]
    show ((List.replicate (2 * 640) (2 ^ 19)).all chk && (A == A)) = true
    have hall : (List.replicate (2 * 640) (2 ^ 19)).all chk = true :=
      List.all_eq_true.mpr fun x hx => by rw [(List.mem_replicate.mp hx).2]; decide
    rw [hall, Bool.true_and]
    exact beq_self_eq_true A

end Formal.Crypto.MlDsaVerify
