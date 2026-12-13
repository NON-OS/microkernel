/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The rights bits of receive, signal and wait.** `right_recv`,
`right_signal`, `right_wait`: the constants of the extracted code, read.
-/

import NonosExtraction.CapCoreIpcViewRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

namespace NonosExtraction.CapCoreView

theorem right_recv : capabilities.core.ipc.types.RIGHT_RECV = ok 2#u16 := by
  unfold capabilities.core.ipc.types.RIGHT_RECV; rfl

theorem right_signal : capabilities.core.ipc.notify.RIGHT_SIGNAL = ok 1#u16 := by
  unfold capabilities.core.ipc.notify.RIGHT_SIGNAL; rfl

theorem right_wait : capabilities.core.ipc.notify.RIGHT_WAIT = ok 2#u16 := by
  unfold capabilities.core.ipc.notify.RIGHT_WAIT; rfl

end NonosExtraction.CapCoreView
