/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**What a step does, as a label.** `Act` names a call with what the caller
passes and what the kernel chooses for it: the handles, rights, badge and
message of the call, the fresh object, pid, slot or frames it is given, and
the thread an IPC call meets. It leaves out everything the step reads from
the state: the capabilities behind the handles, the message and badge a
receive takes, the frame a mapping gets, the caller a reply goes to.
`Does st a`: the step `st` is the call `a`. Both ends of a thread are the
one label `threadLeave`. Two runs make the same calls when their steps carry
the same labels.
-/

import Formal.Cap.Spec

namespace Formal.Cap

inductive Act where
  | create (c : Pid) (o : ObjRef) (kind : Kind) (r : Rights) (h : Handle)
  | copy (c : Pid) (hs hd : Handle) (r : Rights)
  | mint (c : Pid) (hs hd : Handle) (r : Rights) (b : Badge)
  | transfer (c : Pid) (he hs : Handle) (dst : Slot)
  | move (c : Pid) (hs hd : Handle)
  | delete (c : Pid) (h : Handle)
  | revoke (c : Pid) (h : Handle)
  | spawn (c child : Pid) (verified : Caps) (o : ObjRef) (r : Rights) (h : Handle)
  | exit (p : Pid)
  | threadJoin (c t : Pid)
  | threadLeave (t : Pid)
  | send (c : Pid) (h : Handle) (r : Pid) (m : List Nat) (call : Bool)
  | sendBlock (c : Pid) (h : Handle) (m : List Nat) (call : Bool)
  | recv (c : Pid) (h : Handle) (q : Pid)
  | recvBlock (c : Pid) (h : Handle)
  | reply (c : Pid) (m : List Nat)
  | signal (c : Pid) (h : Handle) (bits : Nat)
  | wait (c : Pid) (h : Handle)
  | memCreate (c : Pid) (o : ObjRef) (r : Rights) (h : Handle) (fs : List Nat)
  | asMap (c : Pid) (ha hm : Handle) (va i : Nat) (w : Bool)
  | asUnmap (c : Pid) (ha : Handle) (va : Nat)
  | memSeal (c : Pid) (hm : Handle)
  | maskSet (p : Pid) (m : Caps)
  | setPrio (c : Pid) (h : Handle) (l : Nat)

inductive Does {P : Plat} : {s s' : St} → Step P s s' → Act → Prop
  | create {s c o kind r h} {a1 a2 a3 a4 a5} :
      Does (Step.create s c o kind r h a1 a2 a3 a4 a5) (.create c o kind r h)
  | copy {s c hs k hd r} {a1 a2 a3 a4} : Does (Step.copy s c hs k hd r a1 a2 a3 a4) (.copy c hs hd r)
  | mint {s c hs k hd r b} {a1 a2 a3 a4 a5 a6} :
      Does (Step.mint s c hs k hd r b a1 a2 a3 a4 a5 a6) (.mint c hs hd r b)
  | transfer {s c he ke hs k dst hr} {a1 a2 a3 a4 a5 a6 a7 a8} :
      Does (Step.transfer s c he ke hs k dst hr a1 a2 a3 a4 a5 a6 a7 a8) (.transfer c he hs dst)
  | move {s c hs k hd} {a1 a2 a3} : Does (Step.move s c hs k hd a1 a2 a3) (.move c hs hd)
  | delete {s c h k} {a1 a2} : Does (Step.delete s c h k a1 a2) (.delete c h)
  | revoke {s s' c h k} {a1 a2 a3} : Does (Step.revoke s s' c h k a1 a2 a3) (.revoke c h)
  | spawn {s c m child verified o r h} {a1 a2 a3 a4 a5 a6 a7 a8 a9} :
      Does (Step.spawn s c m child verified o r h a1 a2 a3 a4 a5 a6 a7 a8 a9)
        (.spawn c child verified o r h)
  | exit {s p} {a1 a2 a3} : Does (Step.exit s p a1 a2 a3) (.exit p)
  | threadJoin {s c t} {a1 a2} : Does (Step.threadJoin s c t a1 a2) (.threadJoin c t)
  | threadLeave {s t} {a1} : Does (Step.threadLeave s t a1) (.threadLeave t)
  | threadLeaveLeader {s t} {a1 a2} : Does (Step.threadLeaveLeader s t a1 a2) (.threadLeave t)
  | send {s c h k r hr m call} {a1 a2 a3 a4 a5} :
      Does (Step.send s c h k r hr m call a1 a2 a3 a4 a5) (.send c h r m call)
  | sendBlock {s c h k m call} {a1 a2 a3 a4} :
      Does (Step.sendBlock s c h k m call a1 a2 a3 a4) (.sendBlock c h m call)
  | recv {s c h k q hq b m call} {a1 a2 a3 a4 a5 a6} :
      Does (Step.recv s c h k q hq b m call a1 a2 a3 a4 a5 a6) (.recv c h q)
  | recvBlock {s c h k} {a1 a2 a3 a4 a5} :
      Does (Step.recvBlock s c h k a1 a2 a3 a4 a5) (.recvBlock c h)
  | reply {s c q m} {a1 a2} : Does (Step.reply s c q m a1 a2) (.reply c m)
  | signal {s c h k bits} {a1 a2 a3 a4} :
      Does (Step.signal s c h k bits a1 a2 a3 a4) (.signal c h bits)
  | wait {s c h k} {a1 a2 a3 a4} : Does (Step.wait s c h k a1 a2 a3 a4) (.wait c h)
  | memCreate {s c o r h fs} {a1 a2 a3 a4} :
      Does (Step.memCreate s c o r h fs a1 a2 a3 a4) (.memCreate c o r h fs)
  | asMap {s c ha ka hm km va i f w} {a1 a2 a3 a4 a5 a6 a7 a8 a9} :
      Does (Step.asMap s c ha ka hm km va i f w a1 a2 a3 a4 a5 a6 a7 a8 a9)
        (.asMap c ha hm va i w)
  | asUnmap {s c ha ka va} {a1 a2 a3 a4} :
      Does (Step.asUnmap s c ha ka va a1 a2 a3 a4) (.asUnmap c ha va)
  | memSeal {s c hm km} {a1 a2 a3 a4} : Does (Step.memSeal s c hm km a1 a2 a3 a4) (.memSeal c hm)
  | maskSet {s p m} {a1 a2 a3} : Does (Step.maskSet s p m a1 a2 a3) (.maskSet p m)
  | setPrio {s c h k l} {a1 a2 a3 a4 a5} : Does (Step.setPrio s c h k l a1 a2 a3 a4 a5) (.setPrio c h l)

end Formal.Cap
