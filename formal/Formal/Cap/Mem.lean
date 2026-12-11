/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

Memory objects and address spaces on the capability core: the invariant every
reachable state satisfies, and what it gives.

* A page is mapped only by a holder of the address space with Map and of the
  memory object with Map, and with MapWrite when the mapping is writable.
* Every mapped frame is a frame of the object it is mapped through, and every
  frame belongs to at most one object: two mappings of one physical frame are
  mappings of one memory object, so no frame is shared outside an object.
* A sealed object has no writable mapping, and stays sealed.
-/

import Formal.Cap.Ipc

namespace Formal.Cap

open St

structure MemInv (s : St) : Prop where
  /-- A mapping maps a frame of its object, at the page it names, and that
      frame is owned by the object. -/
  mapFrame : ∀ a va e, s.mem.maps a va = some e →
    (s.mem.frames e.mo)[e.page]? = some e.frame ∧ s.mem.owner e.frame = some e.mo
  /-- The frames of an object are owned by it. -/
  framesOwned : ∀ o f, f ∈ s.mem.frames o → s.mem.owner f = some o
  /-- A writable mapping is never to a sealed object. -/
  writeUnsealed : ∀ a va e, s.mem.maps a va = some e → e.write = true → s.mem.sealed e.mo = false
  /-- An object the kernel has not created has no frames. -/
  uncreated : ∀ o, s.created o = none → s.mem.frames o = []

theorem meminv_init (P : Plat) : MemInv (init P) where
  mapFrame := by intro a va e h; cases h
  framesOwned := by intro o f h; cases h
  writeUnsealed := by intro a va e h; cases h
  uncreated := by intro o _; rfl

/-- Steps that leave memory alone and create no object keep the invariant. -/
theorem meminv_of_same {s s' : St} (M : MemInv s) (hm : s'.mem = s.mem)
    (hc : ∀ o, s'.created o = none → s.created o = none) : MemInv s' where
  mapFrame := by intro a va e h; rw [hm] at h ⊢; exact M.mapFrame a va e h
  framesOwned := by intro o f h; rw [hm] at h ⊢; exact M.framesOwned o f h
  writeUnsealed := by intro a va e h; rw [hm] at h ⊢; exact M.writeUnsealed a va e h
  uncreated := by intro o h; rw [hm]; exact M.uncreated o (hc o h)

/-- The frame of a mapping is owned by its object, so its object has a frame. -/
theorem mapped_created {s : St} (M : MemInv s) {a va e} (h : s.mem.maps a va = some e) :
    s.mem.frames e.mo ≠ [] := by
  intro hnil
  have := (M.mapFrame a va e h).1
  rw [hnil] at this; cases this

theorem meminv_memCreate {s : St} {c : Pid} {o : ObjRef} {r : Rights} {h : Handle} {fs : List Nat}
    (M : MemInv s) (ho : s.created o = none) (hfree : ∀ f ∈ fs, s.mem.owner f = none) :
    MemInv (memCreatePost s c o r h fs) := by
  have FR : ∀ o', (memCreatePost s c o r h fs).mem.frames o' = if o' = o then fs else s.mem.frames o' :=
    fun _ => rfl
  have OW : ∀ f, (memCreatePost s c o r h fs).mem.owner f = if f ∈ fs then some o else s.mem.owner f :=
    fun _ => rfl
  have MP : (memCreatePost s c o r h fs).mem.maps = s.mem.maps := rfl
  have SE : (memCreatePost s c o r h fs).mem.sealed = s.mem.sealed := rfl
  have CR : ∀ o', (memCreatePost s c o r h fs).created o' = if o' = o then some (.memoryObject, r)
      else s.created o' := fun _ => rfl
  have empty : s.mem.frames o = [] := M.uncreated o ho
  -- a frame some object already owns is not one of the new frames
  have notnew : ∀ f o', s.mem.owner f = some o' → f ∉ fs := by
    intro f o' hown hin; rw [hfree f hin] at hown; cases hown
  constructor
  · intro a va e he
    rw [MP] at he
    obtain ⟨h1, h2⟩ := M.mapFrame a va e he
    have hne : e.mo ≠ o := by intro eq; have := mapped_created M he; rw [eq] at this; exact this empty
    rw [FR, if_neg hne, OW, if_neg (notnew _ _ h2)]
    exact ⟨h1, h2⟩
  · intro o' f hf
    rw [FR] at hf; rw [OW]
    split at hf
    · rw [if_pos hf]; rename_i e; rw [e]
    · have h2 := M.framesOwned o' f hf
      rw [if_neg (notnew _ _ h2)]; exact h2
  · intro a va e he hw; rw [MP] at he; rw [SE]; exact M.writeUnsealed a va e he hw
  · intro o' hc
    rw [CR] at hc
    split at hc
    · cases hc
    · rename_i hne; rw [FR, if_neg hne]; exact M.uncreated o' hc

theorem asMap_maps (s : St) (a va mo i f : Nat) (w : Bool) (a' va' : Nat) :
    (asMapPost s a va mo i f w).mem.maps a' va' =
      if a' = a ∧ va' = va then some ⟨mo, i, f, w⟩ else s.mem.maps a' va' := by
  show setF s.mem.maps a (setF (s.mem.maps a) va _) a' va' = _
  unfold setF
  by_cases h1 : a' = a <;> by_cases h2 : va' = va <;> simp [h1, h2]

theorem asUnmap_maps (s : St) (a va : Nat) (a' va' : Nat) :
    (asUnmapPost s a va).mem.maps a' va' =
      if a' = a ∧ va' = va then none else s.mem.maps a' va' := by
  show setF s.mem.maps a (setF (s.mem.maps a) va none) a' va' = _
  unfold setF
  by_cases h1 : a' = a <;> by_cases h2 : va' = va <;> simp [h1, h2]

theorem meminv_asMap {s : St} {a va mo i f : Nat} {w : Bool} (M : MemInv s)
    (hf : (s.mem.frames mo)[i]? = some f) (hw : w = true → s.mem.sealed mo = false) :
    MemInv (asMapPost s a va mo i f w) := by
  have MP := asMap_maps s a va mo i f w
  have hown : s.mem.owner f = some mo := by
    apply M.framesOwned mo f
    exact List.mem_of_getElem? hf
  constructor
  · intro a' va' e he
    rw [MP] at he
    split at he
    · cases he; exact ⟨hf, hown⟩
    · exact M.mapFrame a' va' e he
  · intro o f' h; exact M.framesOwned o f' h
  · intro a' va' e he hw'
    rw [MP] at he
    split at he
    · cases he; exact hw hw'
    · exact M.writeUnsealed a' va' e he hw'
  · intro o h; exact M.uncreated o h

theorem meminv_asUnmap {s : St} {a va : Nat} (M : MemInv s) : MemInv (asUnmapPost s a va) := by
  have MP := asUnmap_maps s a va
  constructor
  · intro a' va' e he
    rw [MP] at he
    split at he
    · cases he
    · exact M.mapFrame a' va' e he
  · intro o f h; exact M.framesOwned o f h
  · intro a' va' e he hw
    rw [MP] at he
    split at he
    · cases he
    · exact M.writeUnsealed a' va' e he hw
  · intro o h; exact M.uncreated o h

theorem sealPost_maps (s : St) (mo : ObjRef) (a va : Nat) (e : MapEnt)
    (h : (sealPost s mo).mem.maps a va = some e) :
    s.mem.maps a va = some e ∧ ¬ (e.mo = mo ∧ e.write = true) := by
  change (match s.mem.maps a va with
    | some e => if e.mo = mo ∧ e.write = true then none else some e
    | none => none) = some e at h
  cases hm : s.mem.maps a va with
  | none => rw [hm] at h; cases h
  | some e0 =>
    rw [hm] at h
    simp only at h
    split at h
    · cases h
    · rename_i hn; cases h; exact ⟨rfl, hn⟩

theorem meminv_seal {s : St} {mo : ObjRef} (M : MemInv s) : MemInv (sealPost s mo) := by
  have SE : ∀ o, (sealPost s mo).mem.sealed o = if o = mo then true else s.mem.sealed o :=
    fun _ => rfl
  constructor
  · intro a va e he
    exact M.mapFrame a va e (sealPost_maps s mo a va e he).1
  · intro o f h; exact M.framesOwned o f h
  · intro a va e he hw
    obtain ⟨h1, hn⟩ := sealPost_maps s mo a va e he
    rw [SE, if_neg (fun eq => hn ⟨eq, hw⟩)]
    exact M.writeUnsealed a va e h1 hw
  · intro o h; exact M.uncreated o h

/-! ### Every reachable state -/

theorem created_none_back {P : Plat} {s s' : St} (st : Step P s s') (o : ObjRef)
    (h : s'.created o = none) : s.created o = none := by
  cases st with
  | create c o' kind r hh =>
    change setF s.created o' _ o = none at h
    rw [setF_apply] at h; split at h
    · cases h
    · exact h
  | spawn c m child verified o' r hh =>
    change setF s.created o' _ o = none at h
    rw [setF_apply] at h; split at h
    · cases h
    · exact h
  | memCreate c o' r hh fs =>
    change setF s.created o' _ o = none at h
    rw [setF_apply] at h; split at h
    · cases h
    · exact h
  | revoke s2 c hh k _ R => rw [R.created] at h; exact h
  | copy | mint | transfer | move | delete | exit | send | sendBlock | recv | recvBlock | reply
    | signal | wait | asMap | asUnmap | memSeal | setPrio | threadJoin | threadLeave | threadLeaveLeader | maskSet => exact h

theorem meminv_step {P : Plat} {s s' : St} (M : MemInv s) (st : Step P s s') : MemInv s' := by
  have back := created_none_back st
  cases st with
  | memCreate c o r h fs ho _ hfree => exact meminv_memCreate M ho hfree
  | asMap c ha ka hm km va i f w _ _ _ _ _ _ _ hw hf => exact meminv_asMap M hf (fun h => (hw h).2)
  | asUnmap => exact meminv_asUnmap M
  | memSeal => exact meminv_seal M
  | revoke s' c h k _ R _ => exact meminv_of_same M R.mem back
  | create | copy | mint | transfer | move | delete | spawn | exit | send | sendBlock | recv
    | recvBlock | reply | signal | wait | setPrio | threadJoin | threadLeave | threadLeaveLeader | maskSet => exact meminv_of_same M rfl back

theorem meminv_reachable {P : Plat} {s : St} (h : Reachable P s) : MemInv s := by
  induction h with
  | boot => exact meminv_init P
  | step _ st ih => exact meminv_step ih st

/-! ### What the invariant gives -/

/-- **No frame aliasing outside an object.** Two mappings of one physical frame,
    in any address spaces, are mappings of the same memory object. -/
theorem no_frame_aliasing {P : Plat} {s : St} (hr : Reachable P s) {a b va vb : Nat}
    {e1 e2 : MapEnt} (h1 : s.mem.maps a va = some e1) (h2 : s.mem.maps b vb = some e2)
    (hf : e1.frame = e2.frame) : e1.mo = e2.mo := by
  have M := meminv_reachable hr
  have o1 := (M.mapFrame a va e1 h1).2
  have o2 := (M.mapFrame b vb e2 h2).2
  rw [hf, o2] at o1; exact (Option.some.inj o1).symm

/-- **A sealed object has no writable mapping.** -/
theorem sealed_not_writable {P : Plat} {s : St} (hr : Reachable P s) {mo : ObjRef}
    (hs : s.mem.sealed mo = true) {a va : Nat} {e : MapEnt} (he : s.mem.maps a va = some e)
    (hmo : e.mo = mo) : e.write = false := by
  have M := meminv_reachable hr
  cases hw : e.write
  · rfl
  · have := M.writeUnsealed a va e he hw; rw [hmo, hs] at this; cases this

/-- **Sealing is permanent.** -/
theorem sealed_stays {P : Plat} {s s' : St} (st : Step P s s') {mo : ObjRef}
    (hs : s.mem.sealed mo = true) : s'.mem.sealed mo = true := by
  cases st with
  | memSeal c hm km =>
    change setF s.mem.sealed km.obj true mo = true
    rw [setF_apply]; split
    · rfl
    · exact hs
  | memCreate => exact hs
  | revoke s' c h k _ R _ => rw [R.mem]; exact hs
  | create | copy | mint | transfer | move | delete | spawn | exit | send | sendBlock | recv
    | recvBlock | reply | signal | wait | asMap | asUnmap | setPrio | threadJoin | threadLeave | threadLeaveLeader | maskSet => exact hs

/-- **Every mapping is authorised.** A mapping a step makes was made by a
    process holding the address space with Map and the memory object with Map,
    and with MapWrite if the mapping is writable. -/
theorem map_authorized {P : Plat} {s s' : St} (st : Step P s s') {a va : Nat} {e : MapEnt}
    (hnew : s'.mem.maps a va = some e) (hold : s.mem.maps a va ≠ some e) :
    ∃ c ha ka hm km, s.lookup ⟨c, ha⟩ = some ka ∧ ka.obj = a ∧ ka.kind = .addressSpace ∧
      has ka.rights P.asMapRight = true ∧
      s.lookup ⟨c, hm⟩ = some km ∧ km.obj = e.mo ∧ km.kind = .memoryObject ∧
      has km.rights P.mapRight = true ∧ (e.write = true → has km.rights P.mapWriteRight = true) := by
  cases st with
  | asMap c ha ka hm km va0 i f w _ hka hkind hmap hkm hmkind hmr hw _ =>
    rw [asMap_maps] at hnew
    split at hnew
    · rename_i ea
      cases hnew
      exact ⟨c, ha, ka, hm, km, hka, ea.1.symm, hkind, hmap, hkm, rfl, hmkind, hmr,
        fun h => (hw h).1⟩
    · exact absurd hnew hold
  | asUnmap c ha ka va0 =>
    rw [asUnmap_maps] at hnew
    split at hnew
    · cases hnew
    · exact absurd hnew hold
  | memSeal c hm km => exact absurd (sealPost_maps s km.obj a va e hnew).1 hold
  | revoke s' c h k _ R _ => rw [R.mem] at hnew; exact absurd hnew hold
  | create | copy | mint | transfer | move | delete | spawn | exit | send | sendBlock | recv
    | recvBlock | reply | signal | wait | memCreate | setPrio | threadJoin | threadLeave | threadLeaveLeader | maskSet => exact absurd hnew hold

end Formal.Cap
