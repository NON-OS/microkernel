/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The jury draw tree fixed for each epoch (nox/vyper/src/bond_draw.vy). Every
node of the tree, and its total, is one word {live, base, epoch}. A write in
epoch `e` sets the live value, after copying live into base when the word
was last written in an earlier epoch. A read in epoch `e` returns live when
the word was last written in an earlier epoch, and base otherwise. So any
sequence of writes inside an epoch leaves every read of that epoch at the
value the word had when the epoch began (`read_is_start`), and the first
read of a later epoch sees the last value written (`read_later`). A draw
seed public inside an epoch therefore maps onto a tree no call in that
epoch can move.
-/

namespace Formal.Nox.DrawEpoch

/-- One packed word: its live value, its value at the start of the epoch
it was last written in, and that epoch. -/
structure Word where
  live : Nat
  base : Nat
  ep : Nat

/-- `_read`: the value as it stood when epoch `e` began. -/
def read (e : Nat) (w : Word) : Nat :=
  if w.ep < e then w.live else w.base

/-- `_write`: set the live value to `v` in epoch `e`. -/
def write (e : Nat) (w : Word) (v : Nat) : Word :=
  if w.ep < e then { live := v, base := w.live, ep := e }
  else { live := v, base := w.base, ep := e }

/-- Writes in the order they are made, all in epoch `e`. -/
def writes (e : Nat) (w : Word) (vs : List Nat) : Word :=
  vs.foldl (write e) w

theorem write_ep (e : Nat) (w : Word) (v : Nat) : (write e w v).ep = e := by
  unfold write; split <;> rfl

theorem write_live (e : Nat) (w : Word) (v : Nat) : (write e w v).live = v := by
  unfold write; split <;> rfl

/-- One write in epoch `e` leaves the read of epoch `e` where it was. -/
theorem read_write (e : Nat) (w : Word) (v : Nat) (h : w.ep ≤ e) :
    read e (write e w v) = read e w := by
  unfold read write
  by_cases hlt : w.ep < e
  · simp [hlt]
  · have heq : w.ep = e := Nat.le_antisymm h (Nat.not_lt.mp hlt)
    simp [hlt, heq]

/-- Any writes in epoch `e`, to a word last written no later than `e`,
leave every read of epoch `e` at the value the word had when `e` began. -/
theorem read_is_start (e : Nat) (vs : List Nat) :
    ∀ w : Word, w.ep ≤ e → read e (writes e w vs) = read e w := by
  induction vs with
  | nil => intro w _; rfl
  | cons v vs ih =>
    intro w h
    unfold writes
    simp only [List.foldl]
    have hstep := read_write e w v h
    have hep : (write e w v).ep ≤ e := by rw [write_ep]; exact Nat.le_refl e
    rw [← hstep]
    exact ih (write e w v) hep

/-- The epoch a word records after writes in `e` is `e`, or its own when no
write came. -/
theorem writes_ep (e : Nat) (vs : List Nat) :
    ∀ w : Word, w.ep ≤ e → (writes e w vs).ep ≤ e := by
  induction vs with
  | nil => intro w h; exact h
  | cons v vs ih =>
    intro w _
    unfold writes
    simp only [List.foldl]
    apply ih
    rw [write_ep]; exact Nat.le_refl e

/-- In any later epoch the read is the last value written. -/
theorem read_later (e e' : Nat) (vs : List Nat) (w : Word) (h : w.ep ≤ e)
    (hl : e < e') : read e' (writes e w vs) = (writes e w vs).live := by
  unfold read
  have : (writes e w vs).ep < e' := Nat.lt_of_le_of_lt (writes_ep e vs w h) hl
  simp [this]

end Formal.Nox.DrawEpoch
