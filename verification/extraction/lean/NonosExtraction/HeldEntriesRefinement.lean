/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Every entry of held.rs keeps the step its core function made.** Each entry
of src/capabilities/held.rs that changes the core state runs one extracted
core function under the lock and, for some, then takes the wake list from
`notice::released`: `run` when the call succeeded and emptied a slot
(`empties`), `set_class_mask` when the mask change emptied any, and
`leave_process` always; `join_thread` and `open_process` take none.
`Entry` names the five and `wakes` says which wake. `entry_keeps_abs`: for
every entry, the state the lock holds afterwards has the abstraction `absI`
of the state the core function returned, so `run_refines`,
`set_mask_refines`, `join_refines` and the leave and close refinements hold
of the state the kernel keeps. held.rs itself takes a spin lock and is not
extracted; `afterWake` is its sequence as written there. `hroom`: `actor` and
`via` together hold at most `usize::MAX` entries.
-/
import NonosExtraction.ReleasedRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.Released
open NonosExtraction.CapCoreView

/-- The entries of held.rs that change the core state. -/
inductive Entry | run | setClassMask | leaveProcess | joinThread | openProcess

/-- Whether the entry takes the wake list, given whether its core call
    succeeded and emptied a slot (`run`) or emptied any (`set_class_mask`). -/
def wakes : Entry → Bool → Bool
  | .run, e => e
  | .setClassMask, e => e
  | .leaveProcess, _ => true
  | .joinThread, _ => false
  | .openProcess, _ => false

/-- The state after the entry: the core result, then `released` when it wakes. -/
def afterWake (w : Bool) (h : Held) : Result Held :=
  if w then do let (_, h') ← capabilities.core.notice.released h; ok h' else ok h

/-- `released` leaves the abstraction as it was. -/
theorem released_absI (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (h : Held)
    (hroom : h.waits.actor.length + h.waits.via.length ≤ Std.Usize.max) :
    ∃ w h', capabilities.core.notice.released h = ok (w, h') ∧
      absI kd base (tabs h') h'.ipc h'.clock = absI kd base (tabs h) h.ipc h.clock := by
  have hs := released_frame h hroom
  cases e : capabilities.core.notice.released h with
  | ok r => rw [e] at hs; obtain ⟨w, h'⟩ := r; simp only [WP.spec_ok] at hs
            exact ⟨w, h', rfl, by rw [hs]; rfl⟩
  | fail _ => rw [e] at hs; simp at hs
  | div => rw [e] at hs; simp at hs

/-- Every entry of held.rs returns, and the state it leaves has the abstraction
    of the state its core function returned. -/
theorem entry_keeps_abs (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (x : Entry) (e : Bool) (h : Held)
    (hroom : h.waits.actor.length + h.waits.via.length ≤ Std.Usize.max) :
    ∃ h', afterWake (wakes x e) h = ok h' ∧
      absI kd base (tabs h') h'.ipc h'.clock = absI kd base (tabs h) h.ipc h.clock := by
  unfold afterWake
  split
  · obtain ⟨w, h', hr, ha⟩ := released_absI kd base h hroom
    exact ⟨h', by simp [hr], ha⟩
  · exact ⟨h, rfl, rfl⟩

end NonosExtraction.Released

#print axioms NonosExtraction.Released.released_absI
#print axioms NonosExtraction.Released.entry_keeps_abs
