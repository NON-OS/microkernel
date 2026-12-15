/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How many reviews a City takes from peers (userland/city_agora/src/bound.rs):
at most 32 from one peer address and 256 from all peers in a window of an
hour. A window starts when the last one is an hour old or the clock went
back. `take` makes the steps bound.rs makes, in its order; the time is a
natural number, as a u64 that never wraps here, and the map of the peers a
function. formal/scripts/bound_diff.sh runs both on the same takes.

Proven: over any takes inside one window, those taken and the count held
before come to at most 256 (`window_all`), and from any one peer to at most
32 (`window_peer`); so from an empty window, at most 256 and 32
(`fresh_all`, `fresh_peer`), however many addresses send.
-/

namespace Formal.Agora

def PER_PEER : Nat := 32
def PER_WINDOW : Nat := 256
def WINDOW_MS : Nat := 3600000

structure Bound (α : Type) where
  windowFrom : Nat
  taken : Nat
  byPeer : α → Nat

variable {α : Type} [DecidableEq α]

/-- The window has run out, or the clock went back. -/
def Bound.over (b : Bound α) (now : Nat) : Prop :=
  WINDOW_MS ≤ now - b.windowFrom ∨ now < b.windowFrom

instance (b : Bound α) (now : Nat) : Decidable (b.over now) := by
  unfold Bound.over; exact inferInstance

def Bound.fresh (b : Bound α) (now : Nat) : Bound α :=
  if b.over now then ⟨now, 0, fun _ => 0⟩ else b

/-- One review from `peer` at `now`: the bound after, and whether taken. -/
def Bound.take (b : Bound α) (peer : α) (now : Nat) : Bound α × Bool :=
  let c := b.fresh now
  if PER_WINDOW ≤ c.taken ∨ PER_PEER ≤ c.byPeer peer then (c, false)
  else (⟨c.windowFrom, c.taken + 1, fun q => if q = peer then c.byPeer peer + 1 else c.byPeer q⟩,
    true)

/-- The peers of the takes that were taken, in order. -/
def accepted : Bound α → List (α × Nat) → List α
  | _, [] => []
  | b, (p, t) :: es =>
    let r := b.take p t
    (if r.2 then [p] else []) ++ accepted r.1 es

omit [DecidableEq α] in
theorem fresh_in {b : Bound α} {now : Nat} (h : ¬b.over now) : b.fresh now = b := by
  simp [Bound.fresh, h]

/-- A take inside the window keeps it, counts one more if taken, and takes
    only below both bounds. -/
theorem take_in {b : Bound α} {p : α} {t : Nat} (h : ¬b.over t) :
    (b.take p t).1.windowFrom = b.windowFrom ∧
    ((b.take p t).2 = true → b.taken < PER_WINDOW ∧ b.byPeer p < PER_PEER ∧
      (b.take p t).1.taken = b.taken + 1 ∧
      ∀ q, (b.take p t).1.byPeer q = if q = p then b.byPeer p + 1 else b.byPeer q) ∧
    ((b.take p t).2 = false → (b.take p t).1 = b) := by
  simp only [Bound.take, fresh_in h]
  split
  · simp
  · rename_i hn
    refine ⟨rfl, fun _ => ⟨by omega, by omega, rfl, fun q => rfl⟩, by simp⟩

theorem window_all (b : Bound α) (es : List (α × Nat)) (hi : b.taken ≤ PER_WINDOW)
    (hw : ∀ e ∈ es, ¬b.over e.2) : (accepted b es).length + b.taken ≤ PER_WINDOW := by
  induction es generalizing b with
  | nil => simpa [accepted] using hi
  | cons e es ih =>
    obtain ⟨p, t⟩ := e
    have ht : ¬b.over t := hw (p, t) (List.mem_cons_self _ _)
    have hr : ∀ e ∈ es, ¬b.over e.2 := fun e he => hw e (List.mem_cons_of_mem _ he)
    obtain ⟨hf, hy, hn⟩ := take_in (p := p) (t := t) ht
    have hr' : ∀ e ∈ es, ¬(b.take p t).1.over e.2 := by
      intro e he; simp only [Bound.over, hf]; exact hr e he
    simp only [accepted]
    cases hok : (b.take p t).2
    · rw [hn hok] at hr' ⊢; simpa using ih b hi hr
    · obtain ⟨hlt, _, hk, _⟩ := hy hok
      have := ih (b.take p t).1 (by omega) hr'
      simp only [if_true, List.length_append, List.length_singleton]
      omega

theorem window_peer (b : Bound α) (es : List (α × Nat)) (q : α) (hi : b.byPeer q ≤ PER_PEER)
    (hw : ∀ e ∈ es, ¬b.over e.2) : (accepted b es).count q + b.byPeer q ≤ PER_PEER := by
  induction es generalizing b with
  | nil => simpa [accepted] using hi
  | cons e es ih =>
    obtain ⟨p, t⟩ := e
    have ht : ¬b.over t := hw (p, t) (List.mem_cons_self _ _)
    have hr : ∀ e ∈ es, ¬b.over e.2 := fun e he => hw e (List.mem_cons_of_mem _ he)
    obtain ⟨hf, hy, hn⟩ := take_in (p := p) (t := t) ht
    have hr' : ∀ e ∈ es, ¬(b.take p t).1.over e.2 := by
      intro e he; simp only [Bound.over, hf]; exact hr e he
    simp only [accepted]
    cases hok : (b.take p t).2
    · rw [hn hok] at hr' ⊢; simpa using ih b hi hr
    · obtain ⟨_, hlt, _, hq⟩ := hy hok
      by_cases hpq : q = p
      · subst hpq
        have := ih (b.take q t).1 (by rw [hq q]; simp; omega) hr'
        rw [hq q] at this
        simp only [if_true, List.count_append, List.count_singleton_self] at this ⊢
        omega
      · have := ih (b.take p t).1 (by rw [hq q, if_neg hpq]; exact hi) hr'
        rw [hq q, if_neg hpq] at this
        have hc : [p].count q = 0 := by simp [List.count_singleton, Ne.symm hpq]
        simp only [if_true, List.count_append, hc]
        omega

/-- From a window just started: at most 256 taken from all peers. -/
theorem fresh_all (now : Nat) (es : List (α × Nat))
    (hw : ∀ e ∈ es, ¬(⟨now, 0, fun _ => 0⟩ : Bound α).over e.2) :
    (accepted (⟨now, 0, fun _ => 0⟩ : Bound α) es).length ≤ PER_WINDOW := by
  have := window_all _ es (Nat.zero_le _) hw
  simpa using this

/-- From a window just started: at most 32 taken from any one peer. -/
theorem fresh_peer (now : Nat) (es : List (α × Nat)) (q : α)
    (hw : ∀ e ∈ es, ¬(⟨now, 0, fun _ => 0⟩ : Bound α).over e.2) :
    (accepted (⟨now, 0, fun _ => 0⟩ : Bound α) es).count q ≤ PER_PEER := by
  have := window_peer _ es q (Nat.zero_le _) hw
  simpa using this

end Formal.Agora
