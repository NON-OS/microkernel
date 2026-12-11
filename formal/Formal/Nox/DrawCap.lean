/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The capped draw weight of review J2 (nox/vyper/src/bond_state.vy,
`_draw_weight` and `_sync`). A machine weighs in the jury draw only while it
could take a seat: active, its warmed bond at least the minimum bond `m`,
its free bond at least the seat lock `m / 10`. It then weighs its warmed
bond capped at `6 m`. So every counted weight lies in `[m, 6 m]`
(`weight_floor`, `weight_cap`): the floor holds by construction, as the
warmed-bond condition admits nothing below `m`.

`share_bound`: a weight of at most `6 m`, beside `k` others of at least `m`
each, holds at most `6 / (6 + k)` of the sum. With the jury minimum of 25
counted machines, `k = 24` gives one fifth (`share_fifth`); a panel that has
excluded 14 of 25 leaves `k = 10`, so `6 / 16`, 37.5 % (`share_panel`).
`panel_floor`: whenever at least 11 machines a panel can still seat remain,
none holds more than 6/16 of their weight, whatever the draw skipped.
`juryCount_eq`: with no release refute pending, the count split by
genesis class equals the slots a draw can seat, so the end of the genesis
period drops those slots at once, with no pruning.

`step`: the count of slots with weight moves by one exactly when a slot
moves between zero and some weight, so it stays the number of slots with
weight (`step_count`).
-/

namespace Formal.Nox.DrawCap

/-- The cap, a multiple of the minimum bond. -/
def CAP_MULT : Nat := 6

/-- The jury minimum. -/
def MIN_MACHINES : Nat := 25

/-- `_draw_weight`. -/
def weight (active : Bool) (warmed free m : Nat) : Nat :=
  if active = true ∧ m ≤ warmed ∧ m / 10 ≤ free then min warmed (CAP_MULT * m) else 0

theorem weight_cap (a : Bool) (warmed free m : Nat) :
    weight a warmed free m ≤ CAP_MULT * m := by
  unfold weight; split
  · exact Nat.min_le_right _ _
  · exact Nat.zero_le _

/-- The minimum bond floor: every counted weight is at least `m`. -/
theorem weight_floor (a : Bool) (warmed free m : Nat) (h : 0 < weight a warmed free m) :
    m ≤ weight a warmed free m := by
  unfold weight at *
  by_cases hc : a = true ∧ m ≤ warmed ∧ m / 10 ≤ free
  · rw [if_pos hc]
    exact Nat.le_min.mpr ⟨hc.2.1, (show m ≤ CAP_MULT * m by unfold CAP_MULT; omega)⟩
  · rw [if_neg hc] at h
    exact absurd h (Nat.lt_irrefl 0)

/-- With a nonzero minimum bond, a machine weighs in exactly when it could
take a seat. -/
theorem weight_pos_iff (a : Bool) (warmed free m : Nat) (hm : 0 < m) :
    0 < weight a warmed free m ↔ (a = true ∧ m ≤ warmed ∧ m / 10 ≤ free) := by
  unfold weight; split
  · rename_i hc
    refine ⟨fun _ => hc, fun _ => ?_⟩
    exact Nat.lt_min.mpr ⟨(show 0 < warmed by omega), (show 0 < CAP_MULT * m by unfold CAP_MULT; omega)⟩
  · rename_i hc
    exact ⟨fun h => absurd h (Nat.lt_irrefl 0), fun h => absurd h hc⟩

theorem sum_ge (m : Nat) : ∀ rest : List Nat, (∀ x ∈ rest, m ≤ x) →
    rest.length * m ≤ rest.sum := by
  intro rest
  induction rest with
  | nil => intro _; simp
  | cons y ys ih =>
    intro h
    have hy : m ≤ y := h y (List.mem_cons_self ..)
    have hys := ih (fun x hx => h x (List.mem_cons_of_mem _ hx))
    simp only [List.length_cons, List.sum_cons, Nat.succ_mul]
    omega

/-- A weight `w ≤ 6 m` beside `k` or more others of at least `m` each:
`(6 + k) w ≤ 6 (w + rest)`, so its share is at most `6 / (6 + k)`. -/
theorem share_bound (w m k : Nat) (rest : List Nat) (hw : w ≤ CAP_MULT * m)
    (hr : ∀ x ∈ rest, m ≤ x) (hk : k ≤ rest.length) :
    (CAP_MULT + k) * w ≤ CAP_MULT * (w + rest.sum) := by
  have hs := sum_ge m rest hr
  have h1 : k * w ≤ k * (CAP_MULT * m) := Nat.mul_le_mul_left k hw
  have h2 : k * m ≤ rest.length * m := Nat.mul_le_mul_right m hk
  unfold CAP_MULT at *
  have h3 : k * (6 * m) = 6 * (k * m) := by
    rw [← Nat.mul_assoc, Nat.mul_comm k 6, Nat.mul_assoc]
  rw [Nat.add_mul, Nat.mul_add]
  omega

/-- 25 counted machines: none holds more than one fifth of the draw. -/
theorem share_fifth (w m : Nat) (rest : List Nat) (hw : w ≤ CAP_MULT * m)
    (hr : ∀ x ∈ rest, m ≤ x) (hk : MIN_MACHINES - 1 ≤ rest.length) :
    5 * w ≤ w + rest.sum := by
  have := share_bound w m 24 rest hw hr (by unfold MIN_MACHINES at hk; omega)
  unfold CAP_MULT at this
  omega

/-- A panel that excluded 14 of 25: one capped machine holds at most 6/16
(37.5 %) of the weight left to it. -/
theorem share_panel (w m : Nat) (rest : List Nat) (hw : w ≤ CAP_MULT * m)
    (hr : ∀ x ∈ rest, m ≤ x) (hk : 10 ≤ rest.length) :
    16 * w ≤ 6 * (w + rest.sum) := by
  have := share_bound w m 10 rest hw hr hk
  unfold CAP_MULT at this
  exact this

theorem sum_erase_add (x : Nat) : ∀ ds : List Nat, x ∈ ds →
    x + (ds.erase x).sum = ds.sum := by
  intro ds
  induction ds with
  | nil => intro h; cases h
  | cons y ys ih =>
    intro h
    by_cases hy : y = x
    · subst hy; simp
    · have hx : x ∈ ys := by
        cases h with
        | head => exact absurd rfl hy
        | tail _ h => exact h
      rw [List.erase_cons_tail (by simpa using hy)]
      simp only [List.sum_cons]
      have := ih hx
      omega

/-- The drawable floor: when at least 11 machines a panel can still seat
remain, each of weight in `[m, 6 m]`, none holds more than 6/16 (37.5 %) of
their weight, whatever was skipped. -/
theorem panel_floor (m : Nat) (ds : List Nat) (hlo : ∀ x ∈ ds, m ≤ x)
    (hhi : ∀ x ∈ ds, x ≤ CAP_MULT * m) (hn : 11 ≤ ds.length) :
    ∀ x ∈ ds, 16 * x ≤ 6 * ds.sum := by
  intro x hx
  have hsum := sum_erase_add x ds hx
  have hlen : (ds.erase x).length = ds.length - 1 := List.length_erase_of_mem hx
  have hr : ∀ y ∈ ds.erase x, m ≤ y := fun y hy => hlo y (List.mem_of_mem_erase hy)
  have := share_panel x m (ds.erase x) (hhi x hx) hr (by omega)
  rw [← hsum]
  exact this

/-- Zero or one. -/
def pos (x : Nat) : Nat := if x = 0 then 0 else 1

/-- `_sync` on the count, from weight `had` to weight `want`. -/
def step (c had want : Nat) : Nat :=
  if had = 0 ∧ want ≠ 0 then c + 1 else if had ≠ 0 ∧ want = 0 then c - 1 else c

/-- The count moves with the slots that have weight: a count that held the
slot as `pos had` holds it as `pos want` afterwards. -/
theorem step_count (c had want : Nat) (h : pos had ≤ c) :
    step c had want + pos had = c + pos want := by
  unfold step pos at *
  by_cases ha : had = 0 <;> by_cases hw : want = 0 <;> simp [ha, hw] at * <;> omega

/-- The jury count of `bond_state._jury_count` with no slot leaving its
class this epoch: the slots of the other class, plus the genesis ones only
while the genesis period lasts. A slot is listed by whether its release is a
genesis release. -/
def juryCount (active : Bool) (slots : List Bool) : Nat :=
  (slots.length - (slots.filter id).length) +
    (if active then (slots.filter id).length else 0)

/-- Which slots a draw can seat when no release refute is pending: every
other-class slot, and the genesis ones only while the period lasts. -/
def liveCount (active : Bool) (slots : List Bool) : Nat :=
  (slots.filter (fun g => !g || active)).length

/-- With no refute pending, the genesis split counts exactly the slots a draw
can seat, at the end of the genesis period included. -/
theorem juryCount_eq (active : Bool) : ∀ slots : List Bool,
    juryCount active slots = liveCount active slots := by
  intro slots
  induction slots with
  | nil => cases active <;> simp [juryCount, liveCount]
  | cons g gs ih =>
    unfold juryCount liveCount at *
    have hle : (gs.filter id).length ≤ gs.length := List.length_filter_le _ _
    cases g <;> cases active <;> simp [List.filter_cons] at * <;> omega

end Formal.Nox.DrawCap
