/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The jury count of review J2 in its two regimes (nox/vyper/src/jury_state.vy,
`_draw_count`, over the words of bond_draw.vy). The bond records, within an
epoch, the first loss of weight of a slot in the class the slot had
(genesis release or other), a move into the genesis class counting as a
loss of the other class; a move out of the genesis class, a join, and every
later loss of a slot the epoch has recorded once record nothing
(`bond_state.downAt`). The jury counts
the slots with weight as the epoch began less the losses: all of them while
the genesis releases count (`a - dn - dg`), only the other class after
(`a - g - dn`), each floored at zero.

`count_bound`: whatever each slot does in the epoch, the count is at most
the slots a draw can seat when no release refute is pending (weight at all
in the first regime, weight in the other class in the second); a count
floored at zero stays below that nonnegative sum. `lose_exact`: with only
losses the count is exact. Joins count from the next epoch, so a join after
a loss makes the count lower than the slots it could seat, never higher.
`one_loss`: no slot is recorded more than once in an epoch whatever it
does, so a set of k slots lowers the count by at most k (`loss_bound`).
-/

namespace Formal.Nox.DrawCount

/-- A slot in the epoch: without weight, or with weight in the genesis
class or the other class. -/
inductive St | lost | gen | oth
  deriving DecidableEq

/-- What can happen to a slot within an epoch (`bond_state._sync`). -/
inductive Ev | lose | joinGen | joinOth | toOth | toGen

/-- A slot with the losses the epoch has recorded for it, by class. -/
structure Slot where
  st : St
  dn : Nat
  dg : Nat
  seen : Bool

/-- The epoch records a loss of the slot in a class, once: a slot it has
recorded (`seen`) is not recorded again. -/
def note (s : Slot) (genesis : Bool) : Slot :=
  if s.seen then s
  else if genesis then { s with dg := s.dg + 1, seen := true }
  else { s with dn := s.dn + 1, seen := true }

/-- `_sync` with `bond_draw._leave` and `_join`: a loss is recorded in the
class the slot had; a move into the genesis class is recorded as a loss of
the other class; a move out of it, and a join, record nothing. -/
def step (s : Slot) : Ev → Slot
  | .lose => match s.st with
    | .gen => { note s true with st := .lost }
    | .oth => { note s false with st := .lost }
    | .lost => s
  | .joinGen => if s.st = .lost then { s with st := .gen } else s
  | .joinOth => if s.st = .lost then { s with st := .oth } else s
  | .toOth => if s.st = .gen then { s with st := .oth } else s
  | .toGen => if s.st = .oth then { note s false with st := .gen } else s

def alive (s : Slot) : Int := if s.st = .lost then 0 else 1
def isOth (s : Slot) : Int := if s.st = .oth then 1 else 0

/-- The invariant for one slot: `start` is 1 when it had weight as the epoch
began, `startOth` when it had it in the other class. Its part of the jury
count is at most what a draw can seat: while the genesis releases count,
`start - dn - dg` against having weight at all; after, `startOth - dn`
against having weight in the other class. Once the epoch has recorded the
slot, its part of both counts is spent. -/
def Inv (start startOth : Int) (s : Slot) : Prop :=
  start - s.dn - s.dg ≤ alive s ∧ startOth - s.dn ≤ isOth s ∧
    (s.seen = true → start - s.dn - s.dg ≤ 0 ∧ startOth - s.dn ≤ 0)

theorem step_inv (start startOth : Int) (s : Slot) (e : Ev)
    (h : Inv start startOth s) : Inv start startOth (step s e) := by
  obtain ⟨h1, h2, h3⟩ := h
  cases e <;> rcases s with ⟨st, dn, dg, seen⟩ <;> cases st <;> cases seen <;>
    simp_all [Inv, step, note, alive, isOth] <;> omega

theorem run_inv (start startOth : Int) : ∀ (evs : List Ev) (s : Slot),
    Inv start startOth s → Inv start startOth (evs.foldl step s) := by
  intro evs
  induction evs with
  | nil => intro s h; exact h
  | cons e es ih => intro s h; exact ih _ (step_inv _ _ s e h)

/-- A slot as the epoch began: weighted in a class, or not. -/
def init (c : St) : Slot := { st := c, dn := 0, dg := 0, seen := false }
def startOf (c : St) : Int := if c = .lost then 0 else 1
def startOthOf (c : St) : Int := if c = .oth then 1 else 0

theorem init_inv (c : St) : Inv (startOf c) (startOthOf c) (init c) := by
  cases c <;> simp [Inv, init, startOf, startOthOf, alive, isOth]

/-- Every slot, whatever happens to it in the epoch, keeps its part of the
count at most what a draw can seat, in both regimes. -/
theorem slot_bound (c : St) (evs : List Ev) :
    Inv (startOf c) (startOthOf c) (evs.foldl step (init c)) :=
  run_inv _ _ evs _ (init_inv c)

/-- Summed over the slots: the count the jury works out is at most the
slots a draw can seat (no refute pending), in both regimes. -/
theorem count_bound : ∀ (xs : List (St × List Ev)),
    ((xs.map fun x => startOf x.1 - (x.2.foldl step (init x.1)).dn
        - (x.2.foldl step (init x.1)).dg).sum
      ≤ (xs.map fun x => alive (x.2.foldl step (init x.1))).sum) ∧
    ((xs.map fun x => startOthOf x.1 - (x.2.foldl step (init x.1)).dn).sum
      ≤ (xs.map fun x => isOth (x.2.foldl step (init x.1))).sum) := by
  intro xs
  induction xs with
  | nil => simp
  | cons x xs ih =>
    have h := slot_bound x.1 x.2
    simp only [List.map_cons, List.sum_cons]
    exact ⟨by have := h.1; have := ih.1; omega, by have := h.2.1; have := ih.2; omega⟩

/-- With only losses (no moves, no joins), the count is exact: each slot
gives exactly what a draw can seat. -/
theorem lose_exact (c : St) (k : Nat) :
    startOf c - ((List.replicate k Ev.lose).foldl step (init c)).dn
      - ((List.replicate k Ev.lose).foldl step (init c)).dg
      = alive ((List.replicate k Ev.lose).foldl step (init c)) := by
  cases k with
  | zero => cases c <;> simp [init, startOf, alive]
  | succ k =>
    have hl : ∀ s : Slot, s.st = .lost → (List.replicate k Ev.lose).foldl step s = s := by
      intro s hs
      induction k generalizing s with
      | zero => rfl
      | succ k ih => simp only [List.replicate_succ, List.foldl_cons]; rw [show step s .lose = s by simp [step, hs]]; exact ih s hs
    simp only [List.replicate_succ, List.foldl_cons]
    cases c <;> simp only [step, note, init] <;> (try rw [hl _ rfl]) <;> simp [startOf, alive]

/-- The losses the epoch holds for one slot: none before it is recorded,
one after, whatever the slot does. -/
def Once (s : Slot) : Prop :=
  s.dn + s.dg ≤ 1 ∧ (s.seen = false → s.dn + s.dg = 0)

theorem step_once (s : Slot) (e : Ev) (h : Once s) : Once (step s e) := by
  obtain ⟨h1, h2⟩ := h
  cases e <;> rcases s with ⟨st, dn, dg, seen⟩ <;> cases st <;> cases seen <;>
    simp_all [Once, step, note] <;> omega

/-- A slot is recorded at most once in an epoch: weight lost and taken
back any number of times lowers the count by one, never by one a time. -/
theorem one_loss (c : St) : ∀ (evs : List Ev),
    (evs.foldl step (init c)).dn + (evs.foldl step (init c)).dg ≤ 1 := by
  have run : ∀ (evs : List Ev) (s : Slot), Once s → Once (evs.foldl step s) := by
    intro evs
    induction evs with
    | nil => intro s h; exact h
    | cons e es ih => intro s h; exact ih _ (step_once s e h)
  intro evs
  exact (run evs (init c) ⟨by simp [init], by simp [init]⟩).1

/-- Summed: k slots, whatever each does, take at most k out of the count. -/
theorem loss_bound : ∀ (xs : List (St × List Ev)),
    (xs.map fun x => (x.2.foldl step (init x.1)).dn
      + (x.2.foldl step (init x.1)).dg).sum ≤ xs.length := by
  intro xs
  induction xs with
  | nil => simp
  | cons x xs ih =>
    have h := one_loss x.1 x.2
    simp only [List.map_cons, List.sum_cons, List.length_cons]
    omega

end Formal.Nox.DrawCount
