/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Integrity over capability slots (M3, first part), on the capability core
specification.

`SlotChanged s s' o`: some slot whose contents differ between `s` and `s'`
held, before or after, a capability to `o`.

- `slot_integrity`: when a step changes a slot naming an object that existed
  before it, some running process held a capability to that object before the
  step. A copy, mint or transfer writes a capability derived from one the
  caller holds; a move or delete touches the caller capability and the
  capabilities derived from it, which name the same object; a revoke clears
  only capabilities derived from those of the caller.
- `slot_integrity_policy`: so a policy containing the authority graph allows
  every such change.
- `obj_integrity`: the same for a notification word, the level of a thread, and a
  memory object frames or seal.
- `maps_integrity`: a change to address space `o` mappings was made by a
  holder of `o`, or is a seal by a holder of a memory object that only removed
  writable mappings of that object.

Open (proof target F2): the acting process named per call rather than shown to
exist. Like `authority_confinement`, objects a step creates are left to the
labelled policy. It is a theorem about the specification; it reaches the
running kernel through the M2 refinement.
-/

import Formal.Cap.Confine
import Formal.Cap.Space

namespace Formal.Cap

open St

/-- A slot that differs between `s` and `s'` held a capability to `o`. -/
def SlotChanged (s s' : St) (o : ObjRef) : Prop :=
  ∃ x, s.lookup x ≠ s'.lookup x ∧
    ((∃ k, s.lookup x = some k ∧ k.obj = o) ∨ (∃ k, s'.lookup x = some k ∧ k.obj = o))

/-- A descendant names the same object as its ancestor. -/
theorem desc_obj {P : Plat} {s : St} (I : Inv P s) {x a : Slot} (hd : Desc s x a) :
    ∀ k, s.lookup x = some k → ∃ ka, s.lookup a = some ka ∧ ka.obj = k.obj := by
  induction hd with
  | child hx hp =>
    intro k hk
    rw [hx] at hk; cases hk
    obtain ⟨k', h1, h2, -⟩ := I.link _ _ _ hx hp
    exact ⟨k', h1, h2⟩
  | trans hx hp _ ih =>
    intro k hk
    rw [hx] at hk; cases hk
    obtain ⟨k', h1, h2, -⟩ := I.link _ _ _ hx hp
    obtain ⟨ka, h3, h4⟩ := ih k' h1
    exact ⟨ka, h3, h4.trans h2⟩

private theorem changed_put {s s' : St} {d : Slot} {kn : Cap} (hd : s.lookup d = none)
    (L : ∀ x, s'.lookup x = if x = d then some kn else s.lookup x) {o : ObjRef}
    (h : SlotChanged s s' o) : kn.obj = o := by
  obtain ⟨x, hne, hk⟩ := h
  by_cases hx : x = d
  · subst hx
    rw [L, if_pos rfl] at hk
    rcases hk with ⟨k, hk, _⟩ | ⟨k, hk, ho⟩
    · rw [hd] at hk; cases hk
    · cases hk; exact ho
  · rw [L, if_neg hx] at hne; exact absurd rfl hne

private theorem changed_same {s s' : St} (L : ∀ x, s'.lookup x = s.lookup x) {o : ObjRef}
    (h : SlotChanged s s' o) : False := by
  obtain ⟨x, hne, -⟩ := h
  exact hne (L x).symm

/-- A slot re-linked away from `x0` held a capability to `x0` object. -/
private theorem changed_relink {P : Plat} {s s' : St} (I : Inv P s) {x0 : Slot} {k : Cap}
    (hk : s.lookup x0 = some k) (np : Option Slot)
    {x : Slot} (L : s'.lookup x = s.lookup x ∨
      s'.lookup x = (s.lookup x).bind (fun c => some (reparent x0 np c)))
    {o : ObjRef} (hne : s.lookup x ≠ s'.lookup x)
    (hk' : (∃ k, s.lookup x = some k ∧ k.obj = o) ∨ (∃ k, s'.lookup x = some k ∧ k.obj = o)) :
    k.obj = o := by
  rcases L with e | e
  · exact absurd e.symm hne
  cases h0 : s.lookup x with
  | none => rw [e, h0] at hne; exact absurd rfl hne
  | some k0 =>
    rw [e, h0] at hne
    by_cases hp : k0.parent = some x0
    · obtain ⟨k', h1, h2, -⟩ := I.link x k0 x0 h0 hp
      rw [hk] at h1; cases h1
      rw [h2]
      rcases hk' with ⟨k1, h3, h4⟩ | ⟨k1, h3, h4⟩
      · rw [h0] at h3; cases h3; exact h4
      · rw [e, h0] at h3; cases h3; rw [reparent_obj] at h4; exact h4
    · exact absurd (by simp [reparent, hp]) hne

private theorem lookup_none_of_mask {s : St} {x : Slot} (h : s.maskOf x.pid = none) :
    s.lookup x = none := by
  unfold St.maskOf at h; unfold St.lookup
  cases hp : s.procs x.pid with
  | none => rfl
  | some _ => rw [hp] at h; cases h

/-- Thread `t` is one of process `c`: `c` is live, `t` acts on `c`
    table, and `t` is `c` first thread or a joined thread that is no
    process. -/
def Member (s : St) (c t : Pid) : Prop :=
  s.maskOf c ≠ none ∧ s.ipc.space t = c ∧ (t = c ∨ s.maskOf t = none)

/-- The actor in the integrity theorems is genuinely one of `c`
    threads, running: in a reachable state (`SpaceInv`), `Acts s c` holds
    exactly when a running thread is a member of `c`. -/
theorem acts_iff_running_member {s : St} (K : SpaceInv s) (c : Pid) :
    Acts s c ↔ ∃ t, s.ipc.th t = .running ∧ Member s c t := by
  constructor
  · rintro ⟨hl, t, hr, hs⟩
    refine ⟨t, hr, hl, hs, ?_⟩
    by_cases e : t = c
    · exact Or.inl e
    · exact Or.inr (K t (by rw [hs]; exact fun h => e h.symm)).2
  · rintro ⟨t, hr, hl, hs, _⟩
    exact ⟨hl, t, hr, hs⟩

/-- **Integrity over capability slots.** A step that changes a slot naming an
    object that existed before it was made possible by a live process holding
    a capability to that object, one of whose threads was running in its
    table (`acts_iff_running_member`). -/
theorem slot_integrity {P : Plat} {s s' : St} (I : Inv P s) (st : Step P s s') {o : ObjRef}
    (hold : s.created o ≠ none) (hc : SlotChanged s s' o) :
    ∃ c, Acts s c ∧ Holds s c o := by
  cases st with
  | create c o' kind r h ho _ hl _ =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    have := changed_put he (lookup_create (by rw [hm]; simp)) hc
    simp only [Cap.root] at this; subst this; exact absurd ho hold
  | memCreate c o' r h fs ho hl _ _ =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    have := changed_put he (fun x => lookup_create (s := s) (by rw [hm]; simp) x) hc
    simp only [Cap.root] at this; subst this; exact absurd ho hold
  | copy c hs k hd r hk _ hl hrun =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    have := changed_put he (lookup_derive (by rw [hm]; simp)) hc
    exact ⟨c, hrun, hs, k, hk, this⟩
  | mint c hs k hd r b hk _ _ _ hl hrun =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    have := changed_put he (lookup_derive (by rw [hm]; simp)) hc
    exact ⟨c, hrun, hs, k, hk, this⟩
  | transfer c he ke hs k dst hr _ _ _ _ _ hk hl hrun =>
    obtain ⟨m, hm, _, _, hdn, _⟩ := hl
    have := changed_put hdn (lookup_derive (by rw [hm]; simp)) hc
    exact ⟨c, hrun, hs, k, hk, this⟩
  | move c hs k hd hk hl hrun =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    have L := lookup_move (k := k) (by rw [hm]; simp) (maskOf_of_lookup hk)
    refine ⟨c, hrun, hs, k, hk, ?_⟩
    obtain ⟨x, hne, hk'⟩ := hc
    by_cases hxd : x = ⟨c, hd⟩
    · subst hxd
      rw [L, if_pos rfl] at hk'
      rcases hk' with ⟨k1, h1, _⟩ | ⟨k1, h1, h2⟩
      · rw [he] at h1; cases h1
      · cases h1; exact h2
    · by_cases hxs : x = ⟨c, hs⟩
      · subst hxs
        rw [L, if_neg hxd, if_pos rfl] at hk'
        rcases hk' with ⟨k1, h1, h2⟩ | ⟨k1, h1, _⟩
        · rw [hk] at h1; cases h1; exact h2
        · cases h1
      · exact changed_relink I hk _ (Or.inr (by rw [L, if_neg hxd, if_neg hxs])) hne hk'
  | delete c h k hk hrun =>
    have L := lookup_delete (k := k) (maskOf_of_lookup hk)
    refine ⟨c, hrun, h, k, hk, ?_⟩
    obtain ⟨x, hne, hk'⟩ := hc
    by_cases hx : x = ⟨c, h⟩
    · subst hx
      rw [L, if_pos rfl] at hk'
      rcases hk' with ⟨k1, h1, h2⟩ | ⟨k1, h1, _⟩
      · rw [hk] at h1; cases h1; exact h2
      · cases h1
    · exact changed_relink I hk _ (Or.inr (by rw [L, if_neg hx])) hne hk'
  | revoke _ c h k hk R hrun =>
    refine ⟨c, hrun, h, k, hk, ?_⟩
    obtain ⟨x, hne, hk'⟩ := hc
    by_cases hd : Desc s x ⟨c, h⟩
    · have hcl := R.cleared x hd
      rcases hk' with ⟨k1, h1, h2⟩ | ⟨k1, h1, _⟩
      · obtain ⟨ka, h3, h4⟩ := desc_obj I hd k1 h1
        rw [hk] at h3; cases h3; rw [h4]; exact h2
      · rw [hcl] at h1; cases h1
    · exact absurd (R.kept x hd).symm hne
  | spawn c m child verified o' r h hm _ hch ho _ _ he _ _ =>
    have hne : c ≠ child := by intro e; subst e; have h2 := hch.2; rw [hm] at h2; cases h2
    have := changed_put (kn := Cap.root o' .process r s.clock) he (fun x => by
      rw [lookup_spawn (by rw [hm]; simp) hne]
      by_cases h1 : x = ⟨c, h⟩
      · simp [h1]
      · by_cases h2 : x.pid = child
        · simp [h1, h2, lookup_none_of_mask (s := s) (x := x) (by rw [h2]; exact hch.2)]
        · simp [h1, h2]) hc
    simp only [Cap.root] at this; subst this; exact absurd ho hold
  | exit p _ hempty _ =>
    exfalso
    obtain ⟨x, hne, -⟩ := hc
    apply hne
    rw [lookup_exit]
    split
    · rename_i hx
      have := hempty x.handle
      rw [show (⟨p, x.handle⟩ : Slot) = x from by rw [← hx]] at this
      exact this
    · rfl
  | send | sendBlock | recv | recvBlock | reply | signal | wait | asMap | asUnmap | memSeal
    | setPrio | threadJoin | threadLeave | threadLeaveLeader => exact (changed_same (fun x => rfl) hc).elim
  | maskSet q m0 => exact (changed_same (fun x => lookup_maskSetPost s q m0 x) hc).elim

/-- Every change to a slot naming an existing object is allowed by any policy
    that contains the authority graph. -/
theorem slot_integrity_policy {P : Plat} {s s' : St} (hr : Reachable P s)
    (pas : Pid → ObjRef → Prop) (hin : ∀ p o, Holds s p o → pas p o) (st : Step P s s')
    {o : ObjRef} (hold : s.created o ≠ none) (hc : SlotChanged s s' o) :
    ∃ c, Acts s c ∧ pas c o := by
  obtain ⟨c, h1, h2⟩ := slot_integrity (inv_reachable hr) st hold hc
  exact ⟨c, h1, hin c o h2⟩

/-! ### Notification words, thread levels and memory objects -/

/-- A notification word, a thread level, or the frames of a memory object or seal
    differs between `s` and `s'` at object `o`. -/
def ObjChanged (s s' : St) (o : ObjRef) : Prop :=
  s.ipc.notif o ≠ s'.ipc.notif o ∨ s.sched.lvl o ≠ s'.sched.lvl o ∨
    s.mem.sealed o ≠ s'.mem.sealed o ∨ s.mem.frames o ≠ s'.mem.frames o

/-- If every object other than `t` is unchanged, a changed object is `t`. -/
private theorem only_at {s s' : St} {o : ObjRef} (hc : ObjChanged s s' o) (t : ObjRef)
    (H : ∀ o, o ≠ t → s'.ipc.notif o = s.ipc.notif o ∧ s'.sched.lvl o = s.sched.lvl o ∧
      s'.mem.sealed o = s.mem.sealed o ∧ s'.mem.frames o = s.mem.frames o) : o = t := by
  apply Classical.byContradiction; intro hne
  obtain ⟨h1, h2, h3, h4⟩ := H o hne
  rcases hc with h | h | h | h
  · exact h h1.symm
  · exact h h2.symm
  · exact h h3.symm
  · exact h h4.symm

private theorem unchanged {s s' : St} (h1 : s'.ipc.notif = s.ipc.notif)
    (h2 : s'.sched.lvl = s.sched.lvl) (h3 : s'.mem.sealed = s.mem.sealed)
    (h4 : s'.mem.frames = s.mem.frames) {o : ObjRef} (hc : ObjChanged s s' o) : False := by
  rcases hc with h | h | h | h
  · exact h (congrFun h1 o).symm
  · exact h (congrFun h2 o).symm
  · exact h (congrFun h3 o).symm
  · exact h (congrFun h4 o).symm

/-- **Integrity over notification words, thread levels and memory objects.**
    A step that changes one of these at an object that existed before it was
    made possible by a running process holding a capability to that object. -/
theorem obj_integrity {P : Plat} {s s' : St} (st : Step P s s') {o : ObjRef}
    (hold : s.created o ≠ none) (hc : ObjChanged s s' o) :
    ∃ c, Acts s c ∧ Holds s c o := by
  cases st with
  | signal c h k bits hrun hk _ _ =>
    have := only_at hc k.obj (fun o ho => ⟨by simp [signalPost, St.tick, setF_apply, ho], rfl, rfl,
      rfl⟩)
    exact ⟨_, ⟨maskOf_of_lookup hk, c, hrun, rfl⟩, h, k, hk, this.symm⟩
  | wait c h k hrun hk _ _ =>
    have := only_at hc k.obj (fun o ho => ⟨by simp [waitPost, St.tick, setF_apply, ho], rfl, rfl,
      rfl⟩)
    exact ⟨_, ⟨maskOf_of_lookup hk, c, hrun, rfl⟩, h, k, hk, this.symm⟩
  | setPrio c h k l hrun hk _ _ _ =>
    have := only_at hc k.obj (fun o ho => ⟨rfl, by simp [setPrioPost, St.tick, setF_apply, ho], rfl,
      rfl⟩)
    exact ⟨c, hrun, h, k, hk, this.symm⟩
  | memSeal c hm km hrun hk _ _ =>
    have := only_at hc km.obj (fun o ho => ⟨rfl, rfl, by simp [sealPost, St.tick, setF_apply, ho],
      rfl⟩)
    exact ⟨c, hrun, hm, km, hk, this.symm⟩
  | memCreate c o' r h fs ho _ _ _ =>
    have := only_at hc o' (fun o hne => ⟨rfl, rfl, rfl,
      by simp [memCreatePost, setF_apply, hne]⟩)
    subst this; exact absurd ho hold
  | revoke _ c h k _ R _ =>
    exact (unchanged (by rw [R.ipc]; rfl) (by rw [R.sched]) (by rw [R.mem]) (by rw [R.mem])
      hc).elim
  | create | copy | mint | transfer | move | delete | spawn | exit | send | sendBlock | recv
    | recvBlock | reply | asMap | asUnmap | threadJoin | threadLeave | threadLeaveLeader | maskSet =>
    exact (unchanged rfl rfl rfl rfl hc).elim

/-- **Integrity over mappings.** A step that changes address space `o`
    mappings was made by a running process holding a capability to `o`, or is
    a seal by a holder of a memory object that only removed writable mappings
    of that object. -/
theorem maps_integrity {P : Plat} {s s' : St} (st : Step P s s') {o : ObjRef}
    (hc : s.mem.maps o ≠ s'.mem.maps o) :
    (∃ c, Acts s c ∧ Holds s c o) ∨
      ∃ c mo, Acts s c ∧ Holds s c mo ∧ ∀ va,
        s'.mem.maps o va = s.mem.maps o va ∨
        (s'.mem.maps o va = none ∧ ∃ e, s.mem.maps o va = some e ∧ e.mo = mo ∧ e.write = true) := by
  cases st with
  | asMap c ha ka hm km va i f w hrun hk _ _ _ _ _ _ _ =>
    refine Or.inl ⟨c, hrun, ha, ka, hk, ?_⟩
    apply Classical.byContradiction; intro hne
    exact hc (by simp [asMapPost, St.tick, setF_apply, Ne.symm hne])
  | asUnmap c ha ka va hrun hk _ _ =>
    refine Or.inl ⟨c, hrun, ha, ka, hk, ?_⟩
    apply Classical.byContradiction; intro hne
    exact hc (by simp [asUnmapPost, St.tick, setF_apply, Ne.symm hne])
  | memSeal c hm km hrun hk _ _ =>
    refine Or.inr ⟨c, km.obj, hrun, ⟨hm, km, hk, rfl⟩, fun va => ?_⟩
    simp only [sealPost, St.tick]
    cases he : s.mem.maps o va with
    | none => exact Or.inl rfl
    | some e =>
      by_cases hw : e.mo = km.obj ∧ e.write = true
      · exact Or.inr ⟨by simp [hw], e, rfl, hw.1, hw.2⟩
      · exact Or.inl (by simp [hw])
  | revoke _ c h k _ R _ => exact (hc (by rw [R.mem])).elim
  | create | copy | mint | transfer | move | delete | spawn | exit | send | sendBlock | recv
    | recvBlock | reply | signal | wait | memCreate | setPrio | threadJoin | threadLeave | threadLeaveLeader | maskSet =>
    exact (hc rfl).elim

end Formal.Cap
