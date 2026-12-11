/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The notification premises of `signal_refines` and `wait_refines` are kept by
every call that writes the tables. Each such call leaves only capabilities
made from one before it with the same object and kind (`CellsFrom`), so
`OneGen` (one live notification object per index) and `NotesRel` (the
the words of the specification are those of the kernel) carry over: `oneGen_from`,
`notesRel_from`, for the core step (`step_oneGen`) and IPC transfer
(`transfer_oneGen`). Fresh tables hold no capability, so both hold of them.
-/

import NonosExtraction.CapCoreNotifyRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem oneGen_from {t u : Tables} (G1 : OneGen t) (hf : CellsFrom t u) : OneGen u := by
  intro y y' k k' hk hk' hn hn' hi
  obtain ⟨z, j, hj, e1, e2, _⟩ := hf y k hk
  obtain ⟨z', j', hj', e1', e2', _⟩ := hf y' k' hk'
  rw [e1, e1'] at hi ⊢
  rw [e2] at hn; rw [e2'] at hn'
  exact G1 z z' j j' hj hj' hn hn' hi

theorem notesRel_from {t u : Tables} {notes : Notes} {n : Formal.Cap.ObjRef → Nat}
    (R : NotesRel t notes n) (hf : CellsFrom t u) : NotesRel u notes n := by
  intro y k hk hn hi
  obtain ⟨z, j, hj, e1, e2, _⟩ := hf y k hk
  rw [e2] at hn
  have hi' : (ixV j.object).val < notes.word.length := by rw [← e1]; exact hi
  have := R z j hj hn hi'
  simp only [e1]; exact this

theorem oneGen_fresh {t : Tables} (F : Fresh t) : OneGen t :=
  fun y _ _ _ hk _ _ _ _ => by rw [fresh_cell F] at hk; cases hk

theorem notesRel_fresh {t : Tables} (F : Fresh t) (notes : Notes) (n : Formal.Cap.ObjRef → Nat) :
    NotesRel t notes n :=
  fun y _ hk _ _ => by rw [fresh_cell F] at hk; cases hk

/-- **Every call of the step of the core keeps `OneGen` and `NotesRel`.** -/
theorem step_oneGen (t : Tables) (clock : Std.U64) (c : Std.U32)
    (call : capabilities.core.types.Call) (I : CoreInv t) (hfit : 2 * total t + 2 ≤ Usize.max)
    (G1 : OneGen t) (notes : Notes) (n : Formal.Cap.ObjRef → Nat) (R : NotesRel t notes n) :
    capabilities.core.step.step t clock c call ⦃ r =>
      OneGen r.2.1 ∧ NotesRel r.2.1 notes n ⦄ := by
  apply WP.spec_mono (step_inv t clock c call I hfit)
  rintro r ⟨_, _, hf⟩
  exact ⟨oneGen_from G1 hf, notesRel_from R hf⟩

/-- **IPC transfer keeps `OneGen` and `NotesRel`.** -/
theorem transfer_oneGen (t : Tables) (ipc : Ipc) (clock : Std.U64) (c ep src : Std.U32)
    (I : CoreInv t) (S : IpcShape ipc) (G1 : OneGen t) (notes : Notes)
    (n : Formal.Cap.ObjRef → Nat) (R : NotesRel t notes n) :
    capabilities.core.ipc.transfer.transfer t ipc clock c ep src ⦃ r =>
      OneGen r.2.1 ∧ NotesRel r.2.1 notes n ⦄ := by
  apply WP.spec_mono (transfer_inv t ipc clock c ep src I S)
  rintro r ⟨_, _, hf⟩
  exact ⟨oneGen_from G1 hf, notesRel_from R hf⟩

#print axioms step_oneGen
#print axioms transfer_oneGen

end NonosExtraction.CapCoreView
