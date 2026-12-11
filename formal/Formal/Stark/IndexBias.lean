/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The bias of a query index drawn by reducing a uniform value below `M` modulo
the domain size `N`.

`count M N i` is how many values below `M` reduce to `i`; `count_eq` gives it
exactly (`M / N`, plus one for the `M % N` smallest indices). The statistical
distance between the reduced index and a uniform one is
`Σ_{i<N} |count_i/M − 1/N| / 2 = sd2 M N / (2MN)`, and `sd_le` bounds
`sd2 M N ≤ N²`, so one index is within `N/(2M)` of uniform. A reduction by a
divisor of `M`, a power-of-two mask of a uniform 64-bit word among them, is
exactly uniform (`sd_zero`). Over `q` independent indices the distances add
(`Hybrid.hybrid`), which gives the `q · N/(2M)` term the sum theorem of
`Soundness.lean` takes.
-/

namespace Formal.Stark.IndexBias

/-- How many `x < M` have `x % N = i`. -/
def count (M N i : Nat) : Nat := ((List.range M).filter (fun x => x % N = i)).length

theorem count_succ (M N i : Nat) :
    count (M + 1) N i = count M N i + (if M % N = i then 1 else 0) := by
  unfold count
  rw [List.range_succ, List.filter_append, List.length_append]
  by_cases h : M % N = i <;> simp [h]

theorem mod_succ (M N : Nat) (hN : 0 < N) :
    (M + 1) % N = if M % N + 1 = N then 0 else M % N + 1 := by
  have hr := Nat.mod_lt M hN
  rcases Nat.lt_or_ge 1 N with h1 | h1
  · rw [Nat.add_mod, Nat.mod_eq_of_lt h1]
    split
    · rename_i h; rw [h, Nat.mod_self]
    · exact Nat.mod_eq_of_lt (by omega)
  · have : N = 1 := by omega
    subst this; simp [Nat.mod_one]

/-- **How many values below `M` reduce to `i`**:
    `N · count + M % N = M + N · [i < M % N]`, that is
    `count = M / N + [i < M % N]`. -/
theorem count_eq (M N i : Nat) (hN : 0 < N) (hi : i < N) :
    N * count M N i + M % N = M + (if i < M % N then N else 0) := by
  induction M with
  | zero => simp [count]
  | succ M ih =>
    rw [count_succ, Nat.mul_add, mod_succ M N hN]
    have hr := Nat.mod_lt M hN
    split at ih <;> (repeat' split) <;> omega

/-- `|a − b|` on natural numbers. -/
def dist (a b : Nat) : Nat := (a - b) + (b - a)

/-- The share of each index is off by at most one part in `N`:
    `|N · count − M| ≤ N`. -/
theorem gap_le (M N i : Nat) (hN : 0 < N) (hi : i < N) : dist (N * count M N i) M ≤ N := by
  have h := count_eq M N i hN hi
  have hr := Nat.mod_lt M hN
  unfold dist
  split at h <;> omega

theorem sum_le {α : Type} (l : List α) (f : α → Nat) (c : Nat) (h : ∀ x ∈ l, f x ≤ c) :
    (l.map f).sum ≤ l.length * c := by
  induction l with
  | nil => simp
  | cons x xs ih =>
    simp only [List.map_cons, List.sum_cons, List.length_cons, Nat.succ_mul]
    have h1 := h x (by simp)
    have h2 := ih (fun y hy => h y (by simp [hy]))
    omega

/-- Twice `M · N` times the statistical distance between the reduced index
    and a uniform one: `Σ_{i<N} |N · count_i − M|`. -/
def sd2 (M N : Nat) : Nat := ((List.range N).map fun i => dist (N * count M N i) M).sum

/-- **The bias of one reduced index is at most `N/(2M)`**: `sd2 ≤ N · N`,
    so `SD = sd2 / (2MN) ≤ N / (2M)`. -/
theorem sd_le (M N : Nat) (hN : 0 < N) : sd2 M N ≤ N * N := by
  have := sum_le (List.range N) (fun i => dist (N * count M N i) M) N
    (fun i hi => gap_le M N i hN (List.mem_range.mp hi))
  simpa [sd2] using this

/-- A reduction by a divisor of `M`, such as a power-of-two mask of a
    64-bit word, is exactly uniform. -/
theorem sd_zero (M N : Nat) (hN : 0 < N) (hd : M % N = 0) : sd2 M N = 0 := by
  have : ∀ i ∈ List.range N, dist (N * count M N i) M = 0 := fun i hi => by
    have h := count_eq M N i hN (List.mem_range.mp hi)
    rw [hd] at h; unfold dist; simp at h; omega
  unfold sd2
  rw [List.map_congr_left this]
  have := sum_le (List.range N) (fun _ => 0) 0 (fun _ _ => Nat.le_refl 0)
  simp only [Nat.mul_zero] at this
  omega

/-- **Format 8 query index is exactly uniform**: the low `bits` bits of a
    uniform 64-bit word (`stark8/src/transcript.rs`), for a domain of
    `2^bits` with `bits ≤ 64`. -/
theorem mask_uniform (bits : Nat) (h : bits ≤ 64) : sd2 (2 ^ 64) (2 ^ bits) = 0 :=
  sd_zero _ _ (Nat.two_pow_pos bits)
    (Nat.mod_eq_zero_of_dvd (Nat.pow_dvd_pow 2 h))

end Formal.Stark.IndexBias
