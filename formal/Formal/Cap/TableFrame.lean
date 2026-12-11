/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Locality of capability tables, the frame half of noninterference between
capsules (F-7), on the capability core specification.

`table_locality`: when a step changes any slot of process `q`, some live
process `c` with a running thread acted, and either `c` is `q` or `c` and `q`
held capabilities to a common object before the step. A copy, mint, move,
create or spawn writes only the caller table; a transfer writes into a
receiver blocked on an endpoint that both hold; a delete, move or revoke
touches other tables only at capabilities derived from, so naming the object
of, the capability of the caller.

`isolated_tables`: so a set of processes no acting outsider shares an object
with keeps every one of its tables across a step taken outside it.
-/

import Formal.Cap.Integrity

namespace Formal.Cap

open St

/-- Some slot of process `q` differs between `s` and `s'`. -/
def TableChanged (s s' : St) (q : Pid) : Prop :=
  ∃ h, s.lookup ⟨q, h⟩ ≠ s'.lookup ⟨q, h⟩

/-- Processes `c` and `q` hold capabilities to a common object. -/
def Shares (s : St) (c q : Pid) : Prop :=
  ∃ o, Holds s c o ∧ Holds s q o

/-- A step that writes one slot changes no table but its owner. -/
theorem put_owner {s s' : St} {d : Slot} {v : Option Cap}
    (L : ∀ x, s'.lookup x = if x = d then v else s.lookup x) {q : Pid}
    (hc : TableChanged s s' q) : d.pid = q := by
  obtain ⟨h, hne⟩ := hc
  by_cases e : (⟨q, h⟩ : Slot) = d
  · rw [← e]
  · rw [L, if_neg e] at hne; exact absurd rfl hne

/-- A slot re-linked away from `x0` named the object of the capability at `x0`. -/
theorem relink_obj {P : Plat} {s : St} (I : Inv P s) {x0 x : Slot} {k : Cap}
    (hk : s.lookup x0 = some k) {np : Option Slot} {v : Option Cap}
    (e : v = (s.lookup x).bind (fun c => some (reparent x0 np c))) (hne : s.lookup x ≠ v) :
    ∃ k0, s.lookup x = some k0 ∧ k0.obj = k.obj := by
  cases h0 : s.lookup x with
  | none => rw [e, h0] at hne; exact absurd rfl hne
  | some k0 =>
    rw [e, h0] at hne
    by_cases hp : k0.parent = some x0
    · obtain ⟨k', h1, h2, -⟩ := I.link x k0 x0 h0 hp
      rw [hk] at h1; cases h1
      exact ⟨k0, rfl, h2.symm⟩
    · exact absurd (by simp [reparent, hp]) hne

/-- A changed slot of `q` that was re-linked away from `c` means sharing. -/
theorem relink_shares {P : Plat} {s : St} (I : Inv P s) {c q : Pid} {hs h : Handle}
    {k : Cap} (hk : s.lookup ⟨c, hs⟩ = some k) {np : Option Slot} {v : Option Cap}
    (e : v = (s.lookup ⟨q, h⟩).bind (fun c' => some (reparent ⟨c, hs⟩ np c')))
    (hne : s.lookup ⟨q, h⟩ ≠ v) : Shares s c q := by
  obtain ⟨k0, h0, ho⟩ := relink_obj I hk e hne
  exact ⟨k.obj, ⟨hs, k, hk, rfl⟩, ⟨h, k0, h0, ho⟩⟩

/-- A step that keeps every slot changes no table. -/
theorem same_tables {s s' : St} (L : ∀ x, s'.lookup x = s.lookup x) {q : Pid}
    (hc : TableChanged s s' q) : False := by
  obtain ⟨h, hne⟩ := hc
  exact hne (L _).symm
