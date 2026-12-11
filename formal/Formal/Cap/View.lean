/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**What a set of processes can see of a state.** `View D s t`: the states `s`
and `t` are the same to the processes of `D`. They agree on which members
live and their class masks; on every slot of every member up to the ghost
derivation time (`Cap.unborn`: no step reads `born`); on the scheduling
maximum and object count of a live member; on which threads act on the table
of a member and what each is doing, its inbox, reply right and wait bits; on
the notification word, level, seal and frames of every object a member
holds; and on the mappings of every address space a member holds. The ghost
clock, the creation records, the frame owners and everything of a process
outside `D` are no part of it.

`Owned s D`: every pid of `D` acts on the table of a member, so no process
outside `D` has a thread at a pid of `D`. `MapSep s D`: an address space a
member holds maps only memory objects no outsider holds.
-/

import Formal.Cap.Domain

namespace Formal.Cap

open St

/-- A capability without its ghost derivation time. -/
def Cap.unborn (k : Cap) : Cap := { k with born := 0 }

structure View (D : Pid → Prop) (s t : St) : Prop where
  mask : ∀ q, D q → t.maskOf q = s.maskOf q
  table : ∀ q, D q → ∀ h, (t.lookup ⟨q, h⟩).map Cap.unborn = (s.lookup ⟨q, h⟩).map Cap.unborn
  maxLvl : ∀ q, D q → s.maskOf q ≠ none → t.sched.maxLvl q = s.sched.maxLvl q
  made : ∀ q, D q → s.maskOf q ≠ none → t.made q = s.made q
  space : ∀ u, D (s.ipc.space u) ∨ D (t.ipc.space u) → t.ipc.space u = s.ipc.space u
  th : ∀ u, D (s.ipc.space u) → t.ipc.th u = s.ipc.th u
  inbox : ∀ u, D (s.ipc.space u) → t.ipc.inbox u = s.ipc.inbox u
  replyTo : ∀ u, D (s.ipc.space u) → t.ipc.replyTo u = s.ipc.replyTo u
  got : ∀ u, D (s.ipc.space u) → t.ipc.got u = s.ipc.got u
  notif : ∀ q o, D q → Holds s q o → t.ipc.notif o = s.ipc.notif o
  lvl : ∀ q o, D q → Holds s q o → t.sched.lvl o = s.sched.lvl o
  sealed : ∀ q o, D q → Holds s q o → t.mem.sealed o = s.mem.sealed o
  frames : ∀ q o, D q → Holds s q o → t.mem.frames o = s.mem.frames o
  maps : ∀ q o, D q → Holds s q o → t.mem.maps o = s.mem.maps o

/-- Every pid of `D` acts on the table of a member. -/
def Owned (s : St) (D : Pid → Prop) : Prop := ∀ q, D q → D (s.ipc.space q)

/-- An address space a member holds maps only memory objects of `D`. -/
def MapSep (s : St) (D : Pid → Prop) : Prop :=
  ∀ q a, D q → Holds s q a → ∀ va e, s.mem.maps a va = some e → Own s D e.mo

/-- A slot two states show alike holds the same capability up to `born`. -/
theorem unborn_some {a b : Option Cap} (e : b.map Cap.unborn = a.map Cap.unborn) {k : Cap}
    (hk : a = some k) : ∃ k', b = some k' ∧ k'.unborn = k.unborn := by
  subst hk
  cases b with
  | none => cases e
  | some k' => exact ⟨k', rfl, Option.some.inj e⟩

theorem unborn_obj {k k' : Cap} (e : k'.unborn = k.unborn) :
    k'.obj = k.obj ∧ k'.kind = k.kind ∧ k'.rights = k.rights ∧ k'.badge = k.badge ∧
      k'.parent = k.parent := by
  cases k; cases k'; simp only [Cap.unborn, Cap.mk.injEq] at e
  obtain ⟨a, b, c, d, f, _⟩ := e
  exact ⟨a, b, c, d, f⟩

/-- A member holds the same objects in two states it sees alike. -/
theorem view_holds {D : Pid → Prop} {s t : St} (V : View D s t) {q : Pid} (hq : D q) {o : ObjRef}
    (h : Holds s q o) : Holds t q o := by
  obtain ⟨hh, k, hk, ho⟩ := h
  obtain ⟨k', hk', e⟩ := unborn_some (V.table q hq hh) hk
  exact ⟨hh, k', hk', (unborn_obj e).1.trans ho⟩

theorem view_refl (D : Pid → Prop) (s : St) : View D s s :=
  ⟨fun _ _ => rfl, fun _ _ _ => rfl, fun _ _ _ => rfl, fun _ _ _ => rfl, fun _ _ => rfl,
    fun _ _ => rfl, fun _ _ => rfl, fun _ _ => rfl, fun _ _ => rfl, fun _ _ _ _ => rfl,
    fun _ _ _ _ => rfl, fun _ _ _ _ => rfl, fun _ _ _ _ => rfl, fun _ _ _ _ => rfl⟩

theorem view_symm {D : Pid → Prop} {s t : St} (V : View D s t) : View D t s := by
  have hb : ∀ q o, D q → Holds t q o → Holds s q o := fun q o hq h => by
    obtain ⟨hh, k, hk, ho⟩ := h
    obtain ⟨k', hk', e⟩ := unborn_some (V.table q hq hh).symm hk
    exact ⟨hh, k', hk', (unborn_obj e).1.trans ho⟩
  have sp : ∀ u, D (t.ipc.space u) → D (s.ipc.space u) := fun u hu => by
    rw [← V.space u (Or.inr hu)]; exact hu
  have live : ∀ q, D q → t.maskOf q ≠ none → s.maskOf q ≠ none := fun q hq h => by
    rw [← V.mask q hq]; exact h
  exact ⟨fun q hq => (V.mask q hq).symm, fun q hq h => (V.table q hq h).symm,
    fun q hq hl => (V.maxLvl q hq (live q hq hl)).symm,
    fun q hq hl => (V.made q hq (live q hq hl)).symm,
    fun u hu => (V.space u hu.symm).symm, fun u hu => (V.th u (sp u hu)).symm,
    fun u hu => (V.inbox u (sp u hu)).symm, fun u hu => (V.replyTo u (sp u hu)).symm,
    fun u hu => (V.got u (sp u hu)).symm, fun q o hq h => (V.notif q o hq (hb q o hq h)).symm,
    fun q o hq h => (V.lvl q o hq (hb q o hq h)).symm,
    fun q o hq h => (V.sealed q o hq (hb q o hq h)).symm,
    fun q o hq h => (V.frames q o hq (hb q o hq h)).symm,
    fun q o hq h => (V.maps q o hq (hb q o hq h)).symm⟩

end Formal.Cap
