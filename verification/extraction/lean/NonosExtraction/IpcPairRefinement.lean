/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**IPC calls in two paired runs, of the Rust (F-7).** A send, receive or
reply of the extracted code that answers `Ok`, made by a thread acting
outside `D`, extends one of two paired runs, from the labels its
refinement names: `send_paired_left`, `receive_paired_left`,
`reply_paired_left` and the right forms. The premises are those of
`send_refines`, `receive_refines` and `reply_refines`.
-/

import NonosExtraction.IpcFreshRefinement
import NonosExtraction.CapCoreReplyRefinement
import NonosExtraction.CapCoreLifeRunRefinement

open Aeneas Aeneas.Std Result ControlFlow Formal.Cap
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

section
variable {P : Plat} {kd : Std.U8 → Kind} {D : Pid → Prop} {base s0 t0 x1 : St} {t : Tables}
  {ipc ipc' : Ipc} {clock clock' : Std.U64} {c h : Std.U32}

theorem send_paired_left {msg : Msg} {call : Bool} {x : _} (hsend : P.sendRight = 0)
    (hkd : KindsNamed kd) (S : IpcShape ipc) (Q : QueuesNamed t ipc)
    (e : capabilities.core.ipc.rule.send t ipc clock c h msg call = ok (.Ok x, ipc', clock'))
    (r : Paired P D s0 t0 (absI kd base t ipc clock) x1)
    (hout : ¬ D ((absI kd base t ipc clock).ipc.space c.val)) :
    Paired P D s0 t0 (absI kd base t ipc' clock') x1 :=
  SendAs.paired_left r ((spec_of (send_refines P kd base t ipc clock c h msg call hsend hkd S Q) e).1
    x rfl) hout

theorem send_paired_right {msg : Msg} {call : Bool} {x : _} (hsend : P.sendRight = 0)
    (hkd : KindsNamed kd) (S : IpcShape ipc) (Q : QueuesNamed t ipc)
    (e : capabilities.core.ipc.rule.send t ipc clock c h msg call = ok (.Ok x, ipc', clock'))
    (r : Paired P D s0 t0 x1 (absI kd base t ipc clock))
    (hout : ¬ D ((absI kd base t ipc clock).ipc.space c.val)) :
    Paired P D s0 t0 x1 (absI kd base t ipc' clock') :=
  SendAs.paired_right r ((spec_of (send_refines P kd base t ipc clock c h msg call hsend hkd S Q) e).1
    x rfl) hout

theorem receive_paired_left {land : Std.U32} {x : _} (hrecv : P.recvRight = 1)
    (hkd : KindsNamed kd) (S : IpcShape ipc) (Q : SendersNamed t ipc)
    (e : capabilities.core.ipc.rule.receive t ipc clock c h land = ok (.Ok x, ipc', clock'))
    (r : Paired P D s0 t0 (absI kd base t ipc clock) x1)
    (hout : ¬ D ((absI kd base t ipc clock).ipc.space c.val)) :
    Paired P D s0 t0 (absI kd base t ipc' clock') x1 :=
  RecvAs.paired_left r ((spec_of (receive_refines P kd base t ipc clock c h land hrecv hkd S Q) e).1
    x rfl) hout

theorem receive_paired_right {land : Std.U32} {x : _} (hrecv : P.recvRight = 1)
    (hkd : KindsNamed kd) (S : IpcShape ipc) (Q : SendersNamed t ipc)
    (e : capabilities.core.ipc.rule.receive t ipc clock c h land = ok (.Ok x, ipc', clock'))
    (r : Paired P D s0 t0 x1 (absI kd base t ipc clock))
    (hout : ¬ D ((absI kd base t ipc clock).ipc.space c.val)) :
    Paired P D s0 t0 x1 (absI kd base t ipc' clock') :=
  RecvAs.paired_right r ((spec_of (receive_refines P kd base t ipc clock c h land hrecv hkd S Q) e).1
    x rfl) hout

theorem reply_paired_left {msg : Msg} {q : _} (S : IpcShape ipc)
    (e : capabilities.core.ipc.reply.reply ipc clock c msg = ok (.Ok q, ipc', clock'))
    (r : Paired P D s0 t0 (absI kd base t ipc clock) x1)
    (hout : ¬ D ((absI kd base t ipc clock).ipc.space c.val)) :
    Paired P D s0 t0 (absI kd base t ipc' clock') x1 := by
  have d := (spec_of (reply_refines P kd base t ipc clock c msg S) e).1 q rfl
  exact Paired.left_as r d hout (fun _ _ f => fresh_reply d f)

theorem reply_paired_right {msg : Msg} {q : _} (S : IpcShape ipc)
    (e : capabilities.core.ipc.reply.reply ipc clock c msg = ok (.Ok q, ipc', clock'))
    (r : Paired P D s0 t0 x1 (absI kd base t ipc clock))
    (hout : ¬ D ((absI kd base t ipc clock).ipc.space c.val)) :
    Paired P D s0 t0 x1 (absI kd base t ipc' clock') := by
  have d := (spec_of (reply_refines P kd base t ipc clock c msg S) e).1 q rfl
  exact Paired.right_as r d hout (fun _ _ f => fresh_reply d f)
end

#print axioms send_paired_left
#print axioms send_paired_right
#print axioms receive_paired_left
#print axioms receive_paired_right
#print axioms reply_paired_left
#print axioms reply_paired_right

end NonosExtraction.CapCoreView
