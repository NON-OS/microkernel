/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`core::mask::narrow` refines the class mask change.**
`narrow_spec`: from `Good` tables in which a running thread acts on `pid`,
`narrow` is a chain of `Step.delete`s, one for each capability the new
mask `m` shuts out, followed by `Step.maskSet`; the tables and clock it
leaves are that step post state. Named premises: the new mask stays within
the ceiling (`hceil`, kept by the callers of `set_mask`, `caps::apply` and
`install_spawn`), and the clock has room for one tick per slot (`hclk`).
-/

import NonosExtraction.CapCoreMaskLoopRefinement
import NonosExtraction.CapCoreMaskGoodRefinement

open Aeneas Aeneas.Std Result NonosExtraction.CapCoreView Formal.Cap nonos_m_capabilities_core_step

set_option linter.unusedSimpArgs false

namespace NonosExtraction.CapCoreMask

/-- **`narrow` refines the mask change.** From `Good` tables in which a running
    thread acts on `pid`, `narrow` deletes, as a chain of `Step.delete`s by `pid`, each
    labelled (`DelChain`), every
    capability the new mask `m` shuts out, and then is `Step.maskSet`: the
    tables and clock it leaves are the post state of that step. Premises by name:
    `hceil`, the new mask stays within the ceiling (the callers of `set_mask`
    keep it so); `hclk`, the clock has room for one tick per slot. -/
theorem narrow_spec (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : St) (tb : Tables)
    (c : Std.U64) (pid : Std.U32) (m : Std.U64) (G : Good P kd tb) (h64 : System.Platform.numBits = 64)
    (hl : liveB tb pid = true) (hclk : c.val + 4096 ≤ U64.max)
    (hacts : Acts (CapCoreView.abs kd base tb c) pid.val) (hceil : Formal.Within m.val P.ceiling) :
    capabilities.core.mask.narrow tb c pid m ⦃ R =>
      Good P kd R.2.1 ∧ R.2.1.val.length = tb.val.length ∧ liveB R.2.1 pid = true ∧
      ∃ s, DelChain P pid.val (CapCoreView.abs kd base tb c) s ∧
        StepAs P s (maskSetPost s pid.val m.val) (.maskSet pid.val m.val) ∧
        CapCoreView.abs kd s R.2.1 R.2.2 = maskSetPost s pid.val m.val ∧
        SameBut (CapCoreView.abs kd base tb c) s ∧ (R.1.val = 0 → s = CapCoreView.abs kd base tb c) ∧
        (0 < R.1.val → s.ipc = cancelGone s (CapCoreView.abs kd base tb c).ipc) ⦄ := by
  unfold capabilities.core.mask.narrow
  step*
  · have hi : i.val = pid.val := by rw [i_post]; exact cast_u32_usize pid
    rw [hi]; exact lt_of_liveB hl
  · have hi : i.val = pid.val := by rw [i_post]; exact cast_u32_usize pid
    have hil : i.val < tb.val.length := by rw [hi]; exact lt_of_liveB hl
    subst t_post1 t_post2
    have hs := shape_setMask tb i m hil
    have Gu := good_shape hs G
    have hlu : liveB (Slice.set tb i { tb.val[i.val] with mask := m }) pid = true := by
      rw [liveB_shape hs]; exact hl
    have habs : CapCoreView.abs kd (CapCoreView.abs kd base tb c)
        (Slice.set tb i { tb.val[i.val] with mask := m }) c =
        maskSetPost (CapCoreView.abs kd base tb c) pid.val m.val :=
      abs_setMask kd _ tb c i pid hi m hil
    have had0 : ∀ hd : Std.U32, hd.val < (1#usize : Std.Usize).val → ∀ k,
        cell (Slice.set tb i { tb.val[i.val] with mask := m }) ⟨pid, hd⟩ = some k →
        Formal.has m.val k.class.val = true := by
      intro hd hlt k hk
      have h0 : hd.val = 0 := by simp at hlt; omega
      unfold cell at hk; split at hk
      · split at hk
        · rename_i hc; exact absurd h0 hc.2
        · cases hk
      · cases hk
    apply WP.spec_mono (narrow_loop_spec P kd (CapCoreView.abs kd base tb c) pid i hi m h64 tb.val.length
      _ c 0#usize 1#usize Gu (by simp [Slice.set_val_eq]) hlu (by simp) (by simp) (by simp) had0 (by simp; omega)
      ⟨_, DelChain.refl _, habs, hacts, rfl, fun _ => rfl, fun h => by simp at h⟩)
    rintro ⟨g, R1, R2⟩ ⟨GR, hnR, hlR, hadR, s, hst, habsR, hactsR, hsb, h0, hi0⟩
    refine ⟨GR, hnR, hlR, s, hst, StepAs.maskSet s pid.val m.val hactsR.1 hceil ?_, habsR, hsb, h0, hi0⟩
    intro h k hk
    have hk2 : (CapCoreView.abs kd s R1 R2).lookup ⟨pid.val, h⟩ = some k := by
      rw [habsR, lookup_maskSetPost]; exact hk
    rw [lookup_abs] at hk2
    unfold cellN at hk2
    split at hk2
    · rename_i hp
      split at hk2
      · rename_i hh
        cases e : cell R1 (refOf pid.val h hp hh) with
        | none => rw [e] at hk2; cases hk2
        | some k0 =>
          rw [e] at hk2; simp only [Option.map_some, Option.some.injEq] at hk2
          subst hk2
          have hx : refOf pid.val h hp hh = ⟨pid, (refOf pid.val h hp hh).handle⟩ := by
            have := refOf_pid pid.val h hp hh
            cases hr : refOf pid.val h hp hh with
            | mk p' h' => rw [hr] at this; simp only at this; congr 1; exact UScalar.eq_of_val_eq this
          rw [hx] at e
          have hc := GR.classes _ k0 e
          show Formal.has m.val (P.classOf k0.object.val (kd k0.kind)) = true
          rw [hc]; exact hadR _ k0 e
      · cases hk2
    · cases hk2

end NonosExtraction.CapCoreMask

#print axioms NonosExtraction.CapCoreMask.deletePost_maskSetPost
#print axioms NonosExtraction.CapCoreMask.mask_delete
#print axioms NonosExtraction.CapCoreMask.shut_out_spec
#print axioms NonosExtraction.CapCoreMask.narrow_loop_spec
#print axioms NonosExtraction.CapCoreMask.good_shape
#print axioms NonosExtraction.CapCoreMask.abs_setMask
#print axioms NonosExtraction.CapCoreMask.narrow_spec
