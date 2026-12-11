/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Step consistency (F-7), the second unwinding condition.** From two states
a separated set `D` sees alike, the same call (`Act`) by a member, taken in
each, leaves two states `D` sees alike: what a member does next depends
only on what `D` sees. Whether the call can be taken is no part of it: a
fresh object, pid, slot or frame the label names may be free in one state
and not in the other.
-/

import Formal.Cap.ConsRevoke
import Formal.Cap.ConsRecv
import Formal.Cap.ConsThread
import Formal.Cap.ConsMem
import Formal.Cap.ConsRelink
import Formal.Cap.ActBy

namespace Formal.Cap

open St

theorem step_consistent {P : Plat} {D : Pid → Prop} {s t s' t' : St} (B : Both P D s t)
    {st1 : Step P s s'} {st2 : Step P t t'} {l : Act} (d1 : Does st1 l) (d2 : Does st2 l)
    (hD : D (l.actor s)) : View D s' t' := by
  cases d1 with
  | @create c o kind r h a1 a2 a3 a4 a5 =>
    cases d2
    simp only [Act.actor] at hD
    exact cons_create B c o kind r h hD a4.1 (‹Acts t c›).1 a1 (by assumption)
      (Step.create s c o kind r h a1 a2 a3 a4 a5)
  | @copy c hs k hd r a1 a2 a3 a4 =>
    cases d2
    rename_i k' _ hk' _ _
    simp only [Act.actor] at hD
    rw [(B.cap hD a1 hk').2.2.2.1]
    exact cons_derive B ⟨c, hd⟩ r k.badge hD a1 (by assumption) a4.1 (‹Acts t c›).1
      (Step.copy s c hs k hd r a1 a2 a3 a4)
  | @mint c hs k hd r b a1 a2 a3 a4 a5 a6 =>
    cases d2
    simp only [Act.actor] at hD
    exact cons_derive B ⟨c, hd⟩ r b hD a1 (by assumption) a6.1 (‹Acts t c›).1
      (Step.mint s c hs k hd r b a1 a2 a3 a4 a5 a6)
  | @transfer c he ke hs k dst hr a1 a2 a3 a4 a5 a6 a7 a8 =>
    cases d2
    simp only [Act.actor] at hD
    have ⟨m, hm, _⟩ := a7
    obtain ⟨m', hm', -⟩ := ‹Lands P t dst _›
    obtain ⟨-, -, e3, e4, -⟩ := B.cap hD a6 (by assumption)
    rw [e3, e4]
    exact cons_derive B dst k.rights k.badge hD a6 (by assumption) (by rw [hm]; simp)
      (by rw [hm']; simp) (Step.transfer s c he ke hs k dst hr a1 a2 a3 a4 a5 a6 a7 a8)
  | @move c hs k hd a1 a2 a3 =>
    cases d2
    simp only [Act.actor] at hD
    exact cons_move B hD a1 (by assumption) a3.1 (‹Acts t c›).1 (Step.move s c hs k hd a1 a2 a3)
  | @delete c h k a1 a2 =>
    cases d2
    simp only [Act.actor] at hD
    exact cons_delete B hD a1 (by assumption) a2.1 (‹Acts t c›).1 (Step.delete s c h k a1 a2)
  | @revoke _ c h k a1 a2 a3 =>
    cases d2
    exact cons_revoke B a2 (by assumption) (Step.revoke s s' c h k a1 a2 a3)
  | @spawn c m child verified o r h a1 a2 a3 a4 a5 a6 a7 a8 a9 =>
    cases d2
    simp only [Act.actor] at hD
    have e : some _ = some m := (‹t.maskOf c = some _›).symm.trans ((B.view.mask c hD).trans a1)
    cases e
    exact cons_spawn B c child _ o r h hD a9.1 (‹Acts t c›).1
      (fun e => a9.1 (by rw [e]; exact a3.2)) a4 (by assumption)
      (Step.spawn s c m child verified o r h a1 a2 a3 a4 a5 a6 a7 a8 a9)
  | @exit p => cases d2; exact cons_exit B p
  | @threadJoin c t0 => cases d2; exact cons_join B c t0
  | @threadLeave t0 => cases d2 <;> exact cons_leave B t0
  | @threadLeaveLeader t0 => cases d2 <;> exact cons_leave B t0
  | @send c h k r hr m call a1 a2 => cases d2; exact cons_send B hD a2 (by assumption)
  | @sendBlock c h k m call a1 a2 => cases d2; exact cons_sendBlock B hD a2 (by assumption)
  | @recv c h k q hq b m call a1 a2 a3 a4 a5 a6 =>
    cases d2; exact cons_recv B hD a2 a6 (by assumption)
  | @recvBlock c h k a1 a2 => cases d2; exact cons_recvBlock B hD a2 (by assumption)
  | @reply c q m a1 a2 => cases d2; exact cons_reply B hD a2 (by assumption)
  | @signal c h k bits a1 a2 => cases d2; exact cons_signal B hD a2 (by assumption)
  | @wait c h k a1 a2 => cases d2; exact cons_wait B hD a2 (by assumption)
  | @memCreate c o r h fs a1 a2 a3 a4 =>
    cases d2
    simp only [Act.actor] at hD
    exact cons_memCreate B c o r h fs hD a4.1 (‹Acts t c›).1 a1 (by assumption)
      (Step.memCreate s c o r h fs a1 a2 a3 a4)
  | @asMap c ha ka hm km va i f w a1 a2 a3 a4 a5 a6 a7 a8 a9 =>
    cases d2
    simp only [Act.actor] at hD
    exact cons_asMap B w hD a2 (by assumption) a5 (by assumption) a9 (by assumption)
  | @asUnmap c ha ka va a1 a2 =>
    cases d2; simp only [Act.actor] at hD; exact cons_asUnmap B va hD a2 (by assumption)
  | @memSeal c hm km a1 a2 =>
    cases d2; simp only [Act.actor] at hD; exact cons_seal B hD a2 (by assumption)
  | @maskSet p m => cases d2; exact cons_maskSet B p m
  | @setPrio c h k l a1 a2 =>
    cases d2; simp only [Act.actor] at hD; exact cons_setPrio B l hD a2 (by assumption)

end Formal.Cap
