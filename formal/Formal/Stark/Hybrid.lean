/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The hybrid step: `q` independent draws from `P` are within `q · SD(P, U)` of
`q` independent draws from `U`.

A distribution is a weight function `p : α → Nat` over a finite support `xs`
with total `T = Σ p`, so `P(x) = p x / T`. The L1 distance is
`l1 xs p u = Σ |p x − u x|`, and `SD = l1 / (2T)`. A `q`-tuple weight is
the product of its entries' weights (`pw`), over every `q`-tuple of the
support (`tuples`), with total `T^q` (`sum_pw`). `hybrid` proves
`l1 (tuples q) (pw p) (pw u) ≤ q · l1 xs p u · T^(q−1)` when `p` and `u` have
the same total `T`; divided by `2 T^q` this is `SD(P^q, U^q) ≤ q · SD(P, U)`.
-/

namespace Formal.Stark.Hybrid

variable {α : Type}

/-- `|a − b|` for natural numbers. -/
def gap (a b : Nat) : Nat := Int.natAbs ((a : Int) - b)

def sumL (l : List α) (f : α → Nat) : Nat := (l.map f).sum

def l1 (xs : List α) (p u : α → Nat) : Nat := sumL xs fun x => gap (p x) (u x)

/-- Every `q`-tuple of the support. -/
def tuples (xs : List α) : Nat → List (List α)
  | 0 => [[]]
  | q + 1 => xs.flatMap fun x => (tuples xs q).map (x :: ·)

/-- The weight of a tuple: the product of its entries' weights. -/
def pw (p : α → Nat) : List α → Nat
  | [] => 1
  | x :: t => p x * pw p t

theorem gap_mul (a b c d : Nat) : gap (a * b) (c * d) ≤ gap a c * b + c * gap b d := by
  unfold gap
  have e : ((a * b : Nat) : Int) - ((c * d : Nat) : Int) =
      ((a : Int) - c) * b + (c : Int) * ((b : Int) - d) := by
    push_cast
    rw [Int.sub_mul, Int.mul_sub]
    omega
  rw [e]
  calc Int.natAbs (((a : Int) - c) * b + (c : Int) * ((b : Int) - d))
      ≤ Int.natAbs (((a : Int) - c) * b) + Int.natAbs ((c : Int) * ((b : Int) - d)) :=
        Int.natAbs_add_le _ _
    _ = Int.natAbs ((a : Int) - c) * b + c * Int.natAbs ((b : Int) - d) := by
        simp [Int.natAbs_mul]

theorem sumL_le {l : List α} {f g : α → Nat} (h : ∀ x ∈ l, f x ≤ g x) :
    sumL l f ≤ sumL l g := by
  induction l with
  | nil => simp [sumL]
  | cons x xs ih =>
    simp only [sumL, List.map_cons, List.sum_cons] at *
    have := h x (by simp)
    have := ih (fun y hy => h y (by simp [hy]))
    omega

theorem sumL_add (l : List α) (f g : α → Nat) :
    sumL l (fun x => f x + g x) = sumL l f + sumL l g := by
  induction l with
  | nil => simp [sumL]
  | cons x xs ih => simp only [sumL, List.map_cons, List.sum_cons] at *; omega

theorem sumL_mul_right (l : List α) (f : α → Nat) (c : Nat) :
    sumL l (fun x => f x * c) = sumL l f * c := by
  induction l with
  | nil => simp [sumL]
  | cons x xs ih =>
    simp only [sumL, List.map_cons, List.sum_cons] at *; rw [ih, Nat.add_mul]

theorem sumL_mul_left (l : List α) (f : α → Nat) (c : Nat) :
    sumL l (fun x => c * f x) = c * sumL l f := by
  induction l with
  | nil => simp [sumL]
  | cons x xs ih =>
    simp only [sumL, List.map_cons, List.sum_cons] at *; rw [ih, Nat.mul_add]

theorem sumL_append (l m : List α) (f : α → Nat) : sumL (l ++ m) f = sumL l f + sumL m f := by
  induction l with
  | nil => simp [sumL]
  | cons x xs ih => simp only [sumL, List.cons_append, List.map_cons, List.sum_cons] at *; omega

theorem sumL_flatMap (ys : List α) (T : List (List α)) (f : List α → Nat) :
    sumL (ys.flatMap fun x => T.map (x :: ·)) f = sumL ys fun x => sumL T fun t => f (x :: t) := by
  induction ys with
  | nil => simp [sumL]
  | cons y ys ih =>
    rw [List.flatMap_cons, sumL_append, ih]
    simp only [sumL, List.map_cons, List.sum_cons, List.map_map]
    rfl

theorem sumL_tuples_succ (xs : List α) (q : Nat) (f : List α → Nat) :
    sumL (tuples xs (q + 1)) f = sumL xs fun x => sumL (tuples xs q) fun t => f (x :: t) := by
  simp only [tuples]; exact sumL_flatMap xs _ f

/-- **A `q`-tuple weights total `T^q`.** -/
theorem sum_pw (xs : List α) (p : α → Nat) (q : Nat) :
    sumL (tuples xs q) (pw p) = sumL xs p ^ q := by
  induction q with
  | zero => simp [tuples, sumL, pw]
  | succ q ih =>
    rw [sumL_tuples_succ]
    simp only [pw]
    rw [show (fun x => sumL (tuples xs q) fun t => p x * pw p t) =
        (fun x => p x * sumL (tuples xs q) (pw p)) from funext fun x => sumL_mul_left _ _ _]
    rw [sumL_mul_right, ih, Nat.pow_succ, Nat.mul_comm]

/-- **The hybrid step.** With `p` and `u` of one total `T`,
    `l1` over `q`-tuples is at most `q · l1 xs p u · T^(q−1)`. -/
theorem hybrid (xs : List α) (p u : α → Nat) (hT : sumL xs p = sumL xs u) (q : Nat) :
    l1 (tuples xs (q + 1)) (pw p) (pw u) ≤ (q + 1) * l1 xs p u * sumL xs p ^ q := by
  induction q with
  | zero =>
    unfold l1
    rw [sumL_tuples_succ]
    simp [tuples, pw, sumL]
  | succ q ih =>
    unfold l1 at ih ⊢
    rw [sumL_tuples_succ]
    simp only [pw]
    have step : ∀ x ∈ xs, (sumL (tuples xs (q + 1)) fun t => gap (p x * pw p t) (u x * pw u t)) ≤
        gap (p x) (u x) * sumL xs p ^ (q + 1) +
          u x * ((q + 1) * l1 xs p u * sumL xs p ^ q) := by
      intro x _
      calc (sumL (tuples xs (q + 1)) fun t => gap (p x * pw p t) (u x * pw u t))
          ≤ sumL (tuples xs (q + 1)) (fun t => gap (p x) (u x) * pw p t + u x * gap (pw p t) (pw u t)) :=
            sumL_le fun t _ => gap_mul _ _ _ _
        _ = gap (p x) (u x) * sumL xs p ^ (q + 1) +
              u x * sumL (tuples xs (q + 1)) (fun t => gap (pw p t) (pw u t)) := by
            rw [sumL_add, sumL_mul_left, sumL_mul_left, sum_pw]
        _ ≤ gap (p x) (u x) * sumL xs p ^ (q + 1) +
              u x * ((q + 1) * l1 xs p u * sumL xs p ^ q) :=
            Nat.add_le_add_left (Nat.mul_le_mul_left _ ih) _
    calc (sumL xs fun x => sumL (tuples xs (q + 1)) fun t => gap (p x * pw p t) (u x * pw u t))
        ≤ sumL xs (fun x => gap (p x) (u x) * sumL xs p ^ (q + 1) +
            u x * ((q + 1) * l1 xs p u * sumL xs p ^ q)) := sumL_le step
      _ = l1 xs p u * sumL xs p ^ (q + 1) + sumL xs u * ((q + 1) * l1 xs p u * sumL xs p ^ q) := by
          rw [sumL_add, sumL_mul_right, sumL_mul_right]; rfl
      _ = (q + 1 + 1) * l1 xs p u * sumL xs p ^ (q + 1) := by
          rw [← hT, Nat.pow_succ]
          generalize l1 xs p u = L
          generalize sumL xs p ^ q = P
          generalize sumL xs p = T
          rw [Nat.mul_comm T ((q + 1) * L * P)]
          simp only [Nat.add_mul, Nat.one_mul, Nat.mul_assoc]
          omega

end Formal.Stark.Hybrid
