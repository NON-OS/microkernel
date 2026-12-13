/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`core::mask::set_mask` refines the class mask change, IPC included.**
`set_mask_refines`: a call of the extracted `set_mask` (through
`held::set_class_mask`) either leaves `Held` as it was (the process does
not own the table) or is a chain of `Step.delete`s followed by
`Step.maskSet` from `absI` of the state before, ending in `absI` of the
state after: the waiters of every slot the chain emptied are woken once by
`cancel_gone` (`cancel_gone_abs`), as each spec Delete wakes them. Premises
by name: the mask within the ceiling, clock room for a tick per slot, and
the IPC premises of `cancel_gone_abs`. `liveB_of_acts`: a process that acts
has a live table.
-/

import NonosExtraction.CapCoreMaskRefinement
import NonosExtraction.CapCoreLifeRunRefinement

open Aeneas Aeneas.Std Result NonosExtraction.CapCoreView Formal.Cap nonos_m_capabilities_core_step

namespace NonosExtraction.CapCoreMask

theorem liveB_of_acts {kd : Std.U8 → Formal.Cap.Kind} {b : St} {t : Tables} {c : Std.U64}
    {p : Std.U32} (ha : Acts (CapCoreView.abs kd b t c) p.val) : liveB t p = true := by
  have hm := ha.1
  unfold Formal.Cap.St.maskOf CapCoreView.abs at hm
  simp only at hm
  have hp : p.val < 2 ^ 32 := p.hBounds
  unfold liveN at hm; rw [if_pos hp] at hm
  unfold liveB
  cases e : t.val[p.val]? with
  | none => rw [e] at hm; simp at hm
  | some T => rw [e] at hm; cases hT : T.live <;> simp_all

theorem set_mask_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : St)
    (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize) (m : Std.U64)
    (gone : Std.Usize) (h' : capabilities.core.life.Held)
    (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hacts : Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (hceil : Formal.Within m.val P.ceiling)
    (S : IpcShape h.ipc) (hL : h.ipc.th.val.length ≤ 2 ^ 32)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running)
    (hblk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs (tabs h).length q y = y.val)
    (e : capabilities.core.mask.set_mask h pid key m = ok (gone, h')) :
    h' = h ∨ ∃ s, DelChain P pid.val (absI kd base (tabs h) h.ipc h.clock) s ∧
      StepAs P s (maskSetPost s pid.val m.val) (.maskSet pid.val m.val) ∧
      absI kd base (tabs h') h'.ipc h'.clock = maskSetPost s pid.val m.val := by
  let base' : St := { base with ipc := ipcAbs base.ipc h.ipc (tabs h).length }
  have hA : absI kd base (tabs h) h.ipc h.clock = CapCoreView.abs kd base' (tabs h) h.clock := rfl
  unfold capabilities.core.mask.set_mask at e
  cases ho : capabilities.core.life.Held.owned h pid key with
  | fail _ => rw [ho] at e; cases e
  | div => rw [ho] at e; cases e
  | ok b =>
    rw [ho] at e
    simp only [bind_tc_ok] at e
    cases b with
    | false =>
      simp only [Bool.false_eq_true, if_false] at e
      cases e; exact Or.inl rfl
    | true =>
      simp only [if_true, lift, bind_tc_ok, alloc.vec.Vec.deref_mut] at e
      have hn := narrow_spec P kd base' (tabs h) h.clock pid m G h64 (liveB_of_acts hacts) hclk
        (by rw [← hA]; exact hacts) hceil
      cases hs : capabilities.core.mask.narrow (tabs h) h.clock pid m with
      | fail _ =>
        have : capabilities.core.mask.narrow h.tables h.clock pid m = fail _ := hs
        simp [this] at e
      | div =>
        have : capabilities.core.mask.narrow h.tables h.clock pid m = div := hs
        simp [this] at e
      | ok r =>
        obtain ⟨g, s1, i⟩ := r
        have hs' : capabilities.core.mask.narrow h.tables h.clock pid m =
          ok (g, s1, i) := hs
        simp [hs'] at e
        obtain ⟨_, hnR, _, s, hst, hstep, habsR, hsb, h0, hi0⟩ := spec_of hn hs
        right
        refine ⟨s, by rw [hA]; exact hst, hstep, ?_⟩
        simp only at hnR habsR h0 hi0
        have hlen : Slice.length (alloc.vec.Vec.deref s1) = Slice.length (tabs h) := hnR
        by_cases hg : 0 < g.val
        · rw [if_pos hg] at e
          cases hc : capabilities.core.ipc.cancel.cancel_gone (alloc.vec.Vec.deref s1) h.ipc with
          | fail _ => simp [hc] at e
          | div => simp [hc] at e
          | ok wi =>
            obtain ⟨w, i1⟩ := wi
            simp [hc] at e
            obtain ⟨_, rfl⟩ := e
            have cg := cancel_gone_abs kd s (alloc.vec.Vec.deref s1) i base.ipc h.ipc i1 w
              (Slice.length (tabs h)) S hL hpast hblk hc
            have hlk : ∀ x, (CapCoreView.abs kd s (alloc.vec.Vec.deref s1) i).lookup x = s.lookup x := by
              intro x; rw [show alloc.vec.Vec.deref s1 = s1 from rfl, habsR, lookup_maskSetPost]
            have hip : ipcAbs base.ipc i1 (Slice.length (alloc.vec.Vec.deref s1)) = s.ipc := by
              rw [hlen, cg, cancelGone_congr _ hlk, hi0 hg]; rfl
            rw [← habsR]
            show CapCoreView.abs kd { base with ipc := ipcAbs base.ipc i1 (Slice.length (alloc.vec.Vec.deref s1)) }
              (alloc.vec.Vec.deref s1) i = _
            rw [hip]
            conv_rhs => rw [hsb]
            rfl
        · rw [if_neg hg] at e
          simp at e
          obtain ⟨_, rfl⟩ := e
          have e0 := h0 (by omega)
          rw [← habsR, e0]
          unfold absI
          rw [show Slice.length (tabs { h with tables := s1, clock := i }) = Slice.length (tabs h) from hlen]
          rfl

end NonosExtraction.CapCoreMask

#print axioms NonosExtraction.CapCoreMask.liveB_of_acts
#print axioms NonosExtraction.CapCoreMask.set_mask_refines
