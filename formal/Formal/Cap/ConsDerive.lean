/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Step consistency: derivation and creation.** A copy, a mint and a
transfer write one slot with a capability derived from one the caller
holds, the same in both states up to `born` (`cons_derive`). A creation
writes a root capability to an object that was blank in both states
(`Blank`, `MemInv.uncreated`), so the new object is alike (`objs_new`,
`cons_create`, `cons_memCreate`).
-/

import Formal.Cap.ConsTab

namespace Formal.Cap

open St

variable {P : Plat} {D : Pid → Prop} {s t : St}

theorem cons_derive (B : Both P D s t) {c : Pid} {hs : Handle} {k k' : Cap} (dst : Slot)
    (r : Rights) (b : Badge) (hc : D c) (hk : s.lookup ⟨c, hs⟩ = some k)
    (hk' : t.lookup ⟨c, hs⟩ = some k') (hd : s.maskOf dst.pid ≠ none)
    (hd' : t.maskOf dst.pid ≠ none) (st : Step P s (derivePost s ⟨c, hs⟩ dst k r b)) :
    View D (derivePost s ⟨c, hs⟩ dst k r b) (derivePost t ⟨c, hs⟩ dst k' r b) := by
  obtain ⟨e1, e2, -, -, -⟩ := B.cap hc hk hk'
  refine view_tab B.view (maskOf_derive s _ _ _ _ _) (maskOf_derive t _ _ _ _ _) rfl rfl rfl rfl
    rfl rfl rfl rfl rfl rfl ?_ (fun q hq hl => B.view.made q hq hl) B.view.th
    (objs_kept B st rfl rfl rfl rfl rfl rfl rfl)
  intro q hq h
  rw [lookup_derive hd', lookup_derive hd]
  split
  · simp [Cap.unborn, e1, e2]
  · exact B.view.table q hq h

/-- After a call that creates `o'`, blank before in both states, the objects
    members hold are alike when the frames of `o'` are. -/
theorem objs_new {s' t' : St} (B : Both P D s t) (st : Step P s s') {o' : ObjRef}
    {v : Option (Kind × Rights)} (hc : s'.created = setF s.created o' v)
    (ho : s.created o' = none) (ho' : t.created o' = none)
    (n1 : s'.ipc.notif = s.ipc.notif) (n2 : t'.ipc.notif = t.ipc.notif)
    (x1 : s'.sched.lvl = s.sched.lvl) (x2 : t'.sched.lvl = t.sched.lvl)
    (z1 : s'.mem.sealed = s.mem.sealed) (z2 : t'.mem.sealed = t.mem.sealed)
    (w1 : s'.mem.maps = s.mem.maps) (w2 : t'.mem.maps = t.mem.maps)
    (f1 : ∀ o, o ≠ o' → s'.mem.frames o = s.mem.frames o)
    (f2 : ∀ o, o ≠ o' → t'.mem.frames o = t.mem.frames o)
    (hf : t'.mem.frames o' = s'.mem.frames o') :
    ∀ q o, D q → Holds s' q o → ObjSame s' t' o := fun q o hq h => by
  unfold ObjSame; rw [n1, n2, x1, x2, z1, z2, w1, w2]
  by_cases e : o = o'
  · subst e
    obtain ⟨a1, a2, a3, a4⟩ := B.bs o ho
    obtain ⟨b1, b2, b3, b4⟩ := B.bt o ho'
    exact ⟨by rw [a1, b1], by rw [a2, b2], by rw [a3, b3], hf, by rw [a4, b4]⟩
  · rcases seen_new B.is B.js B.ss st hc hq h with e2 | ⟨p, hp, h0⟩
    · exact absurd e2 e
    · obtain ⟨c1, c2, c3, c4, c5⟩ := B.view.obj hp h0
      exact ⟨c1, c2, c3, by rw [f1 o e, f2 o e]; exact c4, c5⟩

theorem create_tab (B : Both P D s t) (c : Pid) (o : ObjRef) (kind : Kind) (r : Rights)
    (h : Handle) (hc : D c) (hl : s.maskOf c ≠ none) (hl' : t.maskOf c ≠ none) :
    (∀ q, D q → ∀ h0, ((createPost t c o kind r h).lookup ⟨q, h0⟩).map Cap.unborn =
      ((createPost s c o kind r h).lookup ⟨q, h0⟩).map Cap.unborn) ∧
    ∀ q, D q → s.maskOf q ≠ none → charge t c kind q = charge s c kind q := by
  refine ⟨fun q hq h0 => ?_, fun q hq hq' => ?_⟩
  · rw [lookup_create hl', lookup_create hl]
    split
    · rfl
    · exact B.view.table q hq h0
  · unfold charge; split
    · rw [setF_apply, setF_apply, B.view.made c hc hl, B.view.made q hq hq']
    · exact B.view.made q hq hq'

theorem cons_create (B : Both P D s t) (c : Pid) (o : ObjRef) (kind : Kind) (r : Rights)
    (h : Handle) (hc : D c) (hl : s.maskOf c ≠ none) (hl' : t.maskOf c ≠ none)
    (ho : s.created o = none) (ho' : t.created o = none)
    (st : Step P s (createPost s c o kind r h)) :
    View D (createPost s c o kind r h) (createPost t c o kind r h) :=
  view_tab B.view (maskOf_create s c o kind r h) (maskOf_create t c o kind r h) rfl rfl rfl rfl
    rfl rfl rfl rfl rfl rfl (create_tab B c o kind r h hc hl hl').1
    (create_tab B c o kind r h hc hl hl').2 B.view.th
    (objs_new B st rfl ho ho' rfl rfl rfl rfl rfl rfl rfl rfl (fun _ _ => rfl) (fun _ _ => rfl)
      ((B.mt.uncreated o ho').trans (B.ms.uncreated o ho).symm))

theorem cons_memCreate (B : Both P D s t) (c : Pid) (o : ObjRef) (r : Rights) (h : Handle)
    (fs : List Nat) (hc : D c) (hl : s.maskOf c ≠ none) (hl' : t.maskOf c ≠ none)
    (ho : s.created o = none) (ho' : t.created o = none)
    (st : Step P s (memCreatePost s c o r h fs)) :
    View D (memCreatePost s c o r h fs) (memCreatePost t c o r h fs) :=
  view_tab B.view (maskOf_create s c o .memoryObject r h) (maskOf_create t c o .memoryObject r h)
    rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl (create_tab B c o .memoryObject r h hc hl hl').1
    (create_tab B c o .memoryObject r h hc hl hl').2 B.view.th
    (objs_new B st rfl ho ho' rfl rfl rfl rfl rfl rfl rfl rfl
      (fun o2 e => by simp [memCreatePost, setF_apply, e])
      (fun o2 e => by simp [memCreatePost, setF_apply, e])
      (by simp [memCreatePost, setF_apply]))

end Formal.Cap
