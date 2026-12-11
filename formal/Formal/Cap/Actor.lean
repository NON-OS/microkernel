/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The process a step is taken by (proof target F2: the acting process named
per call, where the integrity theorems show only that one exists).

`StepBy st a`: process `a` takes the step `st`. A capability, memory or
scheduling call is taken by its caller; an IPC call by the process whose
table the calling thread acts on; a thread join by the process joined; the
end of a thread by the process it acted for; a process exit by the process.
A class mask change is taken by the process whose mask changes: the
specification names no caller for it, and who may ask for one is outside
this model.
-/

import Formal.Cap.Space

namespace Formal.Cap

open St

inductive StepBy {P : Plat} : {s s' : St} → Step P s s' → Pid → Prop
  | create {s c o kind r h} {a1 a2 a3 a4 a5} : StepBy (Step.create s c o kind r h a1 a2 a3 a4 a5) c
  | copy {s c hs k hd r} {a1 a2 a3 a4} : StepBy (Step.copy s c hs k hd r a1 a2 a3 a4) c
  | mint {s c hs k hd r b} {a1 a2 a3 a4 a5 a6} :
      StepBy (Step.mint s c hs k hd r b a1 a2 a3 a4 a5 a6) c
  | transfer {s c he ke hs k dst hr} {a1 a2 a3 a4 a5 a6 a7 a8} :
      StepBy (Step.transfer s c he ke hs k dst hr a1 a2 a3 a4 a5 a6 a7 a8) c
  | move {s c hs k hd} {a1 a2 a3} : StepBy (Step.move s c hs k hd a1 a2 a3) c
  | delete {s c h k} {a1 a2} : StepBy (Step.delete s c h k a1 a2) c
  | revoke {s s' c h k} {a1 a2 a3} : StepBy (Step.revoke s s' c h k a1 a2 a3) c
  | spawn {s c m child verified o r h} {a1 a2 a3 a4 a5 a6 a7 a8 a9} :
      StepBy (Step.spawn s c m child verified o r h a1 a2 a3 a4 a5 a6 a7 a8 a9) c
  | exit {s p} {a1 a2 a3} : StepBy (Step.exit s p a1 a2 a3) p
  | threadJoin {s c t} {a1 a2} : StepBy (Step.threadJoin s c t a1 a2) c
  | threadLeave {s t} {a1} : StepBy (Step.threadLeave s t a1) (s.ipc.space t)
  | threadLeaveLeader {s t} {a1 a2} : StepBy (Step.threadLeaveLeader s t a1 a2) (s.ipc.space t)
  | send {s c h k r hr m call} {a1 a2 a3 a4 a5} :
      StepBy (Step.send s c h k r hr m call a1 a2 a3 a4 a5) (s.ipc.space c)
  | sendBlock {s c h k m call} {a1 a2 a3 a4} :
      StepBy (Step.sendBlock s c h k m call a1 a2 a3 a4) (s.ipc.space c)
  | recv {s c h k q hq b m call} {a1 a2 a3 a4 a5 a6} :
      StepBy (Step.recv s c h k q hq b m call a1 a2 a3 a4 a5 a6) (s.ipc.space c)
  | recvBlock {s c h k} {a1 a2 a3 a4 a5} :
      StepBy (Step.recvBlock s c h k a1 a2 a3 a4 a5) (s.ipc.space c)
  | reply {s c q m} {a1 a2} : StepBy (Step.reply s c q m a1 a2) (s.ipc.space c)
  | signal {s c h k bits} {a1 a2 a3 a4} :
      StepBy (Step.signal s c h k bits a1 a2 a3 a4) (s.ipc.space c)
  | wait {s c h k} {a1 a2 a3 a4} : StepBy (Step.wait s c h k a1 a2 a3 a4) (s.ipc.space c)
  | memCreate {s c o r h fs} {a1 a2 a3 a4} : StepBy (Step.memCreate s c o r h fs a1 a2 a3 a4) c
  | asMap {s c ha ka hm km va i f w} {a1 a2 a3 a4 a5 a6 a7 a8 a9} :
      StepBy (Step.asMap s c ha ka hm km va i f w a1 a2 a3 a4 a5 a6 a7 a8 a9) c
  | asUnmap {s c ha ka va} {a1 a2 a3 a4} : StepBy (Step.asUnmap s c ha ka va a1 a2 a3 a4) c
  | memSeal {s c hm km} {a1 a2 a3 a4} : StepBy (Step.memSeal s c hm km a1 a2 a3 a4) c
  | maskSet {s p m} {a1 a2 a3} : StepBy (Step.maskSet s p m a1 a2 a3) p
  | setPrio {s c h k l} {a1 a2 a3 a4 a5} : StepBy (Step.setPrio s c h k l a1 a2 a3 a4 a5) c

/-- Every step is taken by some process. -/
theorem by_exists {P : Plat} {s s' : St} (st : Step P s s') : ∃ a, StepBy st a := by
  cases st with
  | create => exact ⟨_, by apply StepBy.create <;> assumption⟩
  | copy => exact ⟨_, by apply StepBy.copy <;> assumption⟩
  | mint => exact ⟨_, by apply StepBy.mint <;> assumption⟩
  | transfer c he ke hs k dst hr a1 a2 a3 a4 a5 a6 a7 a8 =>
    exact ⟨_, StepBy.transfer (a1 := a1) (a2 := a2) (a3 := a3) (a4 := a4) (a5 := a5) (a6 := a6)
      (a7 := a7) (a8 := a8)⟩
  | move => exact ⟨_, by apply StepBy.move <;> assumption⟩
  | delete => exact ⟨_, by apply StepBy.delete <;> assumption⟩
  | revoke => exact ⟨_, by apply StepBy.revoke <;> assumption⟩
  | spawn => exact ⟨_, by apply StepBy.spawn <;> assumption⟩
  | exit => exact ⟨_, by apply StepBy.exit <;> assumption⟩
  | threadJoin => exact ⟨_, by apply StepBy.threadJoin <;> assumption⟩
  | threadLeave => exact ⟨_, by apply StepBy.threadLeave <;> assumption⟩
  | threadLeaveLeader => exact ⟨_, by apply StepBy.threadLeaveLeader <;> assumption⟩
  | send => exact ⟨_, by apply StepBy.send <;> assumption⟩
  | sendBlock => exact ⟨_, by apply StepBy.sendBlock <;> assumption⟩
  | recv => exact ⟨_, by apply StepBy.recv <;> assumption⟩
  | recvBlock => exact ⟨_, by apply StepBy.recvBlock <;> assumption⟩
  | reply => exact ⟨_, by apply StepBy.reply <;> assumption⟩
  | signal => exact ⟨_, by apply StepBy.signal <;> assumption⟩
  | wait => exact ⟨_, by apply StepBy.wait <;> assumption⟩
  | memCreate => exact ⟨_, by apply StepBy.memCreate <;> assumption⟩
  | asMap c ha ka hm km va i f w a1 a2 a3 a4 a5 a6 a7 a8 a9 =>
    exact ⟨_, StepBy.asMap (a1 := a1) (a2 := a2) (a3 := a3) (a4 := a4) (a5 := a5) (a6 := a6)
      (a7 := a7) (a8 := a8) (a9 := a9)⟩
  | asUnmap => exact ⟨_, by apply StepBy.asUnmap <;> assumption⟩
  | memSeal => exact ⟨_, by apply StepBy.memSeal <;> assumption⟩
  | maskSet => exact ⟨_, by apply StepBy.maskSet <;> assumption⟩
  | setPrio => exact ⟨_, by apply StepBy.setPrio <;> assumption⟩

end Formal.Cap
