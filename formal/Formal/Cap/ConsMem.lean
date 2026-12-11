/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Step consistency: mappings, the seal and thread levels.** `view_obj`
reduces a step that changes only memory and scheduling levels to the
objects members hold. A map, an unmap, a seal and a priority change by a
member act on objects the member holds, named by the same capabilities in
both states; the frame a mapping gets is read from the frames of a memory
object the member holds.
-/

import Formal.Cap.ConsIpc

namespace Formal.Cap

open St

theorem view_obj {D : Pid → Prop} {s t s' t' : St} (V : View D s t)
    (p1 : s'.procs = s.procs) (p2 : t'.procs = t.procs) (i1 : s'.ipc = s.ipc)
    (i2 : t'.ipc = t.ipc) (d1 : s'.made = s.made) (d2 : t'.made = t.made)
    (x1 : s'.sched.maxLvl = s.sched.maxLvl) (x2 : t'.sched.maxLvl = t.sched.maxLvl)
    (hl : ∀ q o, D q → Holds s q o → t'.sched.lvl o = s'.sched.lvl o)
    (hs : ∀ q o, D q → Holds s q o → t'.mem.sealed o = s'.mem.sealed o)
    (hf : ∀ q o, D q → Holds s q o → t'.mem.frames o = s'.mem.frames o)
    (hm : ∀ q o, D q → Holds s q o → t'.mem.maps o = s'.mem.maps o) : View D s' t' := by
  have l1 : ∀ x, s'.lookup x = s.lookup x := fun x => by unfold lookup; rw [p1]
  have l2 : ∀ x, t'.lookup x = t.lookup x := fun x => by unfold lookup; rw [p2]
  have k1 : ∀ q, s'.maskOf q = s.maskOf q := fun q => by unfold maskOf; rw [p1]
  have k2 : ∀ q, t'.maskOf q = t.maskOf q := fun q => by unfold maskOf; rw [p2]
  have hb : ∀ q o, Holds s' q o → Holds s q o := fun q o ⟨h, k, hk, e⟩ => ⟨h, k, l1 _ ▸ hk, e⟩
  exact
    { mask := fun q hq => by rw [k1, k2]; exact V.mask q hq
      table := fun q hq h => by rw [l1, l2]; exact V.table q hq h
      maxLvl := fun q hq hl => by rw [x1, x2]; exact V.maxLvl q hq (k1 q ▸ hl)
      made := fun q hq hl => by rw [d1, d2]; exact V.made q hq (k1 q ▸ hl)
      space := by rw [i1, i2]; exact V.space
      th := by rw [i1, i2]; exact V.th
      inbox := by rw [i1, i2]; exact V.inbox
      replyTo := by rw [i1, i2]; exact V.replyTo
      got := by rw [i1, i2]; exact V.got
      notif := fun q o hq h => by rw [i1, i2]; exact V.notif q o hq (hb q o h)
      lvl := fun q o hq h => hl q o hq (hb q o h)
      sealed := fun q o hq h => hs q o hq (hb q o h)
      frames := fun q o hq h => hf q o hq (hb q o h)
      maps := fun q o hq h => hm q o hq (hb q o h) }

variable {P : Plat} {D : Pid → Prop} {s t : St}

theorem cons_setPrio (B : Both P D s t) {c : Pid} {h : Handle} {k k' : Cap} (l : Nat)
    (hc : D c) (hk : s.lookup ⟨c, h⟩ = some k) (hk' : t.lookup ⟨c, h⟩ = some k') :
    View D (setPrioPost s k.obj l) (setPrioPost t k'.obj l) := by
  rw [(B.cap hc hk hk').1]
  exact view_obj B.view rfl rfl rfl rfl rfl rfl rfl rfl
    (fun q o hq ho => setF_view (B.view.lvl q o hq ho)) B.view.sealed B.view.frames B.view.maps

theorem cons_asMap (B : Both P D s t) {c : Pid} {ha hm : Handle} {ka ka' km km' : Cap}
    {va i f f' : Nat} (w : Bool) (hc : D c) (h1 : s.lookup ⟨c, ha⟩ = some ka)
    (h1' : t.lookup ⟨c, ha⟩ = some ka') (h2 : s.lookup ⟨c, hm⟩ = some km)
    (h2' : t.lookup ⟨c, hm⟩ = some km') (hf : (s.mem.frames km.obj)[i]? = some f)
    (hf' : (t.mem.frames km'.obj)[i]? = some f') :
    View D (asMapPost s ka.obj va km.obj i f w) (asMapPost t ka'.obj va km'.obj i f' w) := by
  rw [(B.cap hc h2 h2').1, B.view.frames c km.obj hc ⟨hm, km, h2, rfl⟩, hf] at hf'
  cases hf'
  rw [(B.cap hc h1 h1').1, (B.cap hc h2 h2').1]
  refine view_obj B.view rfl rfl rfl rfl rfl rfl rfl rfl B.view.lvl B.view.sealed B.view.frames
    (fun q o hq ho => ?_)
  show setF t.mem.maps ka.obj _ o = setF s.mem.maps ka.obj _ o
  rw [setF_apply, setF_apply, B.view.maps q o hq ho, B.view.maps c ka.obj hc ⟨ha, ka, h1, rfl⟩]

theorem cons_asUnmap (B : Both P D s t) {c : Pid} {ha : Handle} {ka ka' : Cap} (va : Nat)
    (hc : D c) (h1 : s.lookup ⟨c, ha⟩ = some ka) (h1' : t.lookup ⟨c, ha⟩ = some ka') :
    View D (asUnmapPost s ka.obj va) (asUnmapPost t ka'.obj va) := by
  rw [(B.cap hc h1 h1').1]
  refine view_obj B.view rfl rfl rfl rfl rfl rfl rfl rfl B.view.lvl B.view.sealed B.view.frames
    (fun q o hq ho => ?_)
  show setF t.mem.maps ka.obj _ o = setF s.mem.maps ka.obj _ o
  rw [setF_apply, setF_apply, B.view.maps q o hq ho, B.view.maps c ka.obj hc ⟨ha, ka, h1, rfl⟩]

theorem cons_seal (B : Both P D s t) {c : Pid} {hm : Handle} {km km' : Cap} (hc : D c)
    (h2 : s.lookup ⟨c, hm⟩ = some km) (h2' : t.lookup ⟨c, hm⟩ = some km') :
    View D (sealPost s km.obj) (sealPost t km'.obj) := by
  rw [(B.cap hc h2 h2').1]
  refine view_obj B.view rfl rfl rfl rfl rfl rfl rfl rfl B.view.lvl
    (fun q o hq ho => setF_view (B.view.sealed q o hq ho)) B.view.frames (fun q o hq ho => ?_)
  simp only [sealPost, St.tick]; rw [B.view.maps q o hq ho]

end Formal.Cap
