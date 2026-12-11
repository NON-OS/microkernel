/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**The process a label names.** `Act.actor s a` is the process that takes the
call `a` in state `s`: the caller of a capability, memory or scheduling
call, the process whose table the calling thread of an IPC call acts on, the
process a thread joins or ends in, the process that exits or whose class
mask changes. `does_by`: a step with that label is taken by that process
(`StepBy`).
-/

import Formal.Cap.Act
import Formal.Cap.Actor

namespace Formal.Cap

def Act.actor (s : St) : Act → Pid
  | .create c _ _ _ _ | .copy c _ _ _ | .mint c _ _ _ _ | .transfer c _ _ _ | .move c _ _
  | .delete c _ | .revoke c _ | .spawn c _ _ _ _ _ | .threadJoin c _ | .memCreate c _ _ _ _
  | .asMap c _ _ _ _ _ | .asUnmap c _ _ | .memSeal c _ | .setPrio c _ _ => c
  | .exit p | .maskSet p _ => p
  | .threadLeave t => s.ipc.space t
  | .send c _ _ _ _ | .sendBlock c _ _ _ | .recv c _ _ | .recvBlock c _ | .reply c _
  | .signal c _ _ | .wait c _ => s.ipc.space c

theorem does_by {P : Plat} {s s' : St} {st : Step P s s'} {a : Act} (d : Does st a) :
    StepBy st (a.actor s) := by
  cases d with
  | create => apply StepBy.create <;> assumption
  | copy => apply StepBy.copy <;> assumption
  | mint => apply StepBy.mint <;> assumption
  | @transfer c he ke hs k dst hr a1 a2 a3 a4 a5 a6 a7 a8 =>
    exact StepBy.transfer (a1 := a1) (a2 := a2) (a3 := a3) (a4 := a4) (a5 := a5) (a6 := a6)
      (a7 := a7) (a8 := a8)
  | move => apply StepBy.move <;> assumption
  | delete => apply StepBy.delete <;> assumption
  | revoke => apply StepBy.revoke <;> assumption
  | spawn => apply StepBy.spawn <;> assumption
  | exit => apply StepBy.exit <;> assumption
  | threadJoin => apply StepBy.threadJoin <;> assumption
  | threadLeave => apply StepBy.threadLeave <;> assumption
  | threadLeaveLeader => apply StepBy.threadLeaveLeader <;> assumption
  | send => apply StepBy.send <;> assumption
  | sendBlock => apply StepBy.sendBlock <;> assumption
  | recv => apply StepBy.recv <;> assumption
  | recvBlock => apply StepBy.recvBlock <;> assumption
  | reply => apply StepBy.reply <;> assumption
  | signal => apply StepBy.signal <;> assumption
  | wait => apply StepBy.wait <;> assumption
  | memCreate => apply StepBy.memCreate <;> assumption
  | @asMap c ha ka hm km va i f w a1 a2 a3 a4 a5 a6 a7 a8 a9 =>
    exact StepBy.asMap (a1 := a1) (a2 := a2) (a3 := a3) (a4 := a4) (a5 := a5) (a6 := a6)
      (a7 := a7) (a8 := a8) (a9 := a9)
  | asUnmap => apply StepBy.asUnmap <;> assumption
  | memSeal => apply StepBy.memSeal <;> assumption
  | maskSet => apply StepBy.maskSet <;> assumption
  | setPrio => apply StepBy.setPrio <;> assumption

end Formal.Cap
