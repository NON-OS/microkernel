/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Step consistency: revoke and process creation.** A revoke empties the
slots derived from the slot it names. A derivation link joins two slots
that hold the same object (`Inv.link`), so every slot derived from a slot
of a member is a slot of a member (`Sep`), and the same slots are derived
in both states (`desc_view`). A process creation writes a root capability
to a blank Process object and makes a process with an empty table, the
class mask cut from the mask of the creator, which `D` sees.
-/

import Formal.Cap.ConsDerive

namespace Formal.Cap

open St

variable {P : Plat} {D : Pid → Prop} {s t : St}

theorem desc_view (B : Both P D s t) {x a : Slot} (hx : D x.pid) (h : Desc s x a) :
    Desc t x a := by
  induction h with
  | @child x a k hk hp =>
    obtain ⟨k', hk', e⟩ := unborn_some (B.view.table x.pid hx x.handle) hk
    exact Desc.child hk' ((unborn_obj e).2.2.2.2.trans hp)
  | @trans x y a k hk hp _ ih =>
    obtain ⟨k', hk', e⟩ := unborn_some (B.view.table x.pid hx x.handle) hk
    obtain ⟨ky, hy, eo, -⟩ := B.is.link x k y hk hp
    have hyD : D y.pid :=
      (same_side B.ss ⟨y.handle, ky, hy, eo⟩ ⟨x.handle, k, hk, rfl⟩).2 hx
    exact Desc.trans hk' ((unborn_obj e).2.2.2.2.trans hp) (ih hyD)

theorem cons_revoke (B : Both P D s t) {c : Pid} {h : Handle} {s' t' : St}
    (R1 : RevokePost s s' ⟨c, h⟩) (R2 : RevokePost t t' ⟨c, h⟩) (st : Step P s s') :
    View D s' t' := by
  have htab : ∀ q, D q → ∀ h0, (t'.lookup ⟨q, h0⟩).map Cap.unborn =
      (s'.lookup ⟨q, h0⟩).map Cap.unborn := fun q hq h0 => by
    by_cases hd : Desc s ⟨q, h0⟩ ⟨c, h⟩
    · rw [R1.cleared _ hd, R2.cleared _ (desc_view B hq hd)]
    · rw [R1.kept _ hd, R2.kept _ (fun h2 => hd (desc_view B.symm hq h2))]
      exact B.view.table q hq h0
  exact view_tab B.view R1.mask R2.mask (by rw [R1.sched]) (by rw [R2.sched])
    (by rw [R1.ipc]; rfl) (by rw [R2.ipc]; rfl) (by rw [R1.ipc]; rfl) (by rw [R2.ipc]; rfl)
    (by rw [R1.ipc]; rfl) (by rw [R2.ipc]; rfl) (by rw [R1.ipc]; rfl) (by rw [R2.ipc]; rfl)
    htab (fun q hq hl => by rw [R1.made, R2.made]; exact B.view.made q hq hl)
    (fun u hu => by rw [R1.ipc, R2.ipc]; exact cancel_view B.view htab hu)
    (objs_kept B st R1.created (by rw [R1.ipc]; rfl) (by rw [R2.ipc]; rfl) (by rw [R1.sched])
      (by rw [R2.sched]) R1.mem R2.mem)

theorem cons_spawn (B : Both P D s t) (c child : Pid) (m : Caps) (o : ObjRef) (r : Rights)
    (h : Handle) (hc : D c) (hl : s.maskOf c ≠ none) (hl' : t.maskOf c ≠ none)
    (hne : c ≠ child) (ho : s.created o = none) (ho' : t.created o = none)
    (st : Step P s (spawnPost s c child m o r h)) :
    View D (spawnPost s c child m o r h) (spawnPost t c child m o r h) := by
  have V := B.view
  have obj := objs_new B st rfl ho ho' rfl rfl rfl rfl rfl rfl rfl rfl (fun _ _ => rfl)
    (fun _ _ => rfl) ((B.mt.uncreated o ho').trans (B.ms.uncreated o ho).symm)
  have live : ∀ q, q ≠ child → (spawnPost s c child m o r h).maskOf q ≠ none →
      s.maskOf q ≠ none := fun q e hq => by rw [maskOf_spawn, if_neg e] at hq; exact hq
  exact
    { mask := fun q hq => by rw [maskOf_spawn, maskOf_spawn, V.mask q hq]
      table := fun q hq h0 => by
        rw [lookup_spawn hl' hne, lookup_spawn hl hne]
        split
        · rfl
        · split
          · rfl
          · exact V.table q hq h0
      maxLvl := fun q hq hq' => by
        show setF t.sched.maxLvl child _ q = setF s.sched.maxLvl child _ q
        rw [setF_apply, setF_apply, V.maxLvl c hc hl]
        split
        · rfl
        · rename_i e; exact V.maxLvl q hq (live q e hq')
      made := fun q hq hq' => by
        show setF t.made child 0 q = setF s.made child 0 q
        rw [setF_apply, setF_apply]
        split
        · rfl
        · rename_i e; exact V.made q hq (live q e hq')
      space := V.space, th := V.th, inbox := V.inbox, replyTo := V.replyTo, got := V.got
      notif := fun q o hq h => (obj q o hq h).1
      lvl := fun q o hq h => (obj q o hq h).2.1
      sealed := fun q o hq h => (obj q o hq h).2.2.1
      frames := fun q o hq h => (obj q o hq h).2.2.2.1
      maps := fun q o hq h => (obj q o hq h).2.2.2.2 }

end Formal.Cap
