/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.


**The class mask change in two paired runs (F-7).** `set_mask_refines`
names the labels of a mask change that changes the state: a chain of
`.delete pid h` (`DelChain`), then `.maskSet pid m`, all taken by `pid`.
`Masked`: its premises and the call. `mask_paired_left` and
`mask_paired_right`: a mask change of a process outside `D` extends one of
two paired runs, with no premise on fresh processes (`fresh_delete`,
`fresh_maskSet`). The same change in both runs is not stated: the Deletes
depend on what each table holds.
-/

import NonosExtraction.CapCoreSetMaskRefinement

open Aeneas Aeneas.Std Result NonosExtraction.CapCoreView Formal.Cap nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreMask

/-- A `set_mask` call with the premises of `set_mask_refines`. -/
structure Masked (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : St)
    (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize) (m : Std.U64)
    (gone : Std.Usize) (h' : capabilities.core.life.Held) : Prop where
  good : Good P kd (tabs h)
  w64 : System.Platform.numBits = 64
  clk : h.clock.val + 4096 ≤ U64.max
  acts : Acts (absI kd base (tabs h) h.ipc h.clock) pid.val
  ceil : Formal.Within m.val P.ceiling
  shape : IpcShape h.ipc
  len : h.ipc.th.val.length ≤ 2 ^ 32
  past : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running
  blk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
    (tAbs x).slot ≠ none → spaceAbs (tabs h).length q y = y.val
  call : capabilities.core.mask.set_mask h pid key m = ok (gone, h')

section
variable {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} (D : Formal.Cap.Pid → Prop)
  {pid : Std.U32} {key : Std.Usize} {m : Std.U64} {gone : Std.Usize}

theorem masked_does {base : St} {h h' : capabilities.core.life.Held}
    (M : Masked P kd base h pid key m gone h') :
    h' = h ∨ ∃ s, DelChain P pid.val (absI kd base (tabs h) h.ipc h.clock) s ∧
      StepAs P s (maskSetPost s pid.val m.val) (.maskSet pid.val m.val) ∧
      absI kd base (tabs h') h'.ipc h'.clock = maskSetPost s pid.val m.val :=
  set_mask_refines P kd base h pid key m gone h' M.good M.w64 M.clk M.acts M.ceil M.shape M.len
    M.past M.blk M.call

/-- **A mask change of a process outside `D` extends the first of two paired runs.** -/
theorem mask_paired_left {base : St} {h h' : capabilities.core.life.Held} {s0 t0 t1 : St}
    (r : Paired P D s0 t0 (absI kd base (tabs h) h.ipc h.clock) t1)
    (M : Masked P kd base h pid key m gone h') (hout : ¬ D pid.val) :
    Paired P D s0 t0 (absI kd base (tabs h') h'.ipc h'.clock) t1 := by
  rcases masked_does M with rfl | ⟨s, hst, hstep, heq⟩
  · exact r
  · rw [heq]
    exact Paired.left_as (Paired.left_chain r hst hout) hstep hout
      (fun _ _ f => fresh_maskSet hstep f)

/-- **A mask change of a process outside `D` extends the second of two paired runs.** -/
theorem mask_paired_right {base : St} {h h' : capabilities.core.life.Held} {s0 t0 s1 : St}
    (r : Paired P D s0 t0 s1 (absI kd base (tabs h) h.ipc h.clock))
    (M : Masked P kd base h pid key m gone h') (hout : ¬ D pid.val) :
    Paired P D s0 t0 s1 (absI kd base (tabs h') h'.ipc h'.clock) := by
  rcases masked_does M with rfl | ⟨s, hst, hstep, heq⟩
  · exact r
  · rw [heq]
    exact Paired.right_as (Paired.right_chain r hst hout) hstep hout
      (fun _ _ f => fresh_maskSet hstep f)
end

#print axioms mask_paired_left
#print axioms mask_paired_right

end NonosExtraction.CapCoreMask
