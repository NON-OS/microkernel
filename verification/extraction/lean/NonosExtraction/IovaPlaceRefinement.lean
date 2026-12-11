/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where the DMA run of a device is placed in its IOVA space, on the extracted code of
`src/hardware/broker/confine/iova_space.rs`.

A device addresses its buffers by IOVA. A run placed over 0xFEE00000 to
0xFEEFFFFF, the interrupt window, would let the DMA of the device writes raise
arbitrary interrupts instead of reaching memory. The theorem: a run `place`
returns starts at or above the bump pointer and above the first megabyte, is
exactly the length asked, ends within 4 GiB, and lies wholly below the
interrupt window or wholly above it.
-/

import NonosExtraction.ModHardwareBrokerConfineIovaSpace.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_space

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.IovaPlace

private theorem bind_ok {α β : Type} {m : Result α} {k : α → Result β} {v : β}
    (h : (m >>= k) = ok v) : ∃ a, m = ok a ∧ k a = ok v := by
  cases m with
  | ok a => exact ⟨a, rfl, h⟩
  | fail e => cases h
  | div => cases h

/-- **A placed run is clear of the interrupt window and inside 4 GiB.** -/
theorem place_is_clear (next length s e : Std.U64)
    (h : hardware.broker.confine.iova_space.place next length = ok (some (s, e))) :
    next.val ≤ s.val ∧ 0x100000 ≤ s.val ∧ e.val = s.val + length.val ∧ e.val ≤ 2 ^ 32 ∧
      (e.val ≤ 0xFEE00000 ∨ 0xFEF00000 ≤ s.val) := by
  have cB : hardware.broker.confine.iova_space.IOVA_BASE.val = 1048576 := by
    unfold hardware.broker.confine.iova_space.IOVA_BASE; rfl
  have cS : hardware.broker.confine.iova_space.INTERRUPT_WINDOW_START.val = 4276092928 := by
    unfold hardware.broker.confine.iova_space.INTERRUPT_WINDOW_START; rfl
  have cE : hardware.broker.confine.iova_space.INTERRUPT_WINDOW_END.val = 4277141504 := by
    unfold hardware.broker.confine.iova_space.INTERRUPT_WINDOW_END; rfl
  have hL : hardware.broker.confine.iova_space.IOVA_LIMIT = ok ⟨BitVec.ofNat 64 (2 ^ 32)⟩ := by
    unfold hardware.broker.confine.iova_space.IOVA_LIMIT; rfl
  unfold hardware.broker.confine.iova_space.place at h
  by_cases hz : length = 0#u64
  · simp [hz] at h
  simp only [hz, if_false] at h
  obtain ⟨st, hst, h⟩ := bind_ok h
  have hst' : next.val ≤ st.val ∧ 1048576 ≤ st.val := by
    split at hst <;> (simp only [ok.injEq] at hst; subst hst) <;>
      rename_i hc <;> simp only [UScalar.lt_equiv, cB] at hc <;> (try rw [cB]) <;> omega
  simp only [lift, bind_tc_ok] at h
  have s0 := U64.checked_add_bv_spec st length
  cases ho : U64.checked_add st length with
  | none => simp [ho, core.option.Option.is_none] at h
  | some e0 =>
    rw [ho] at s0
    obtain ⟨-, he0, -⟩ := s0
    simp only [ho, core.option.Option.is_none] at h
    obtain ⟨b1, hb1, h⟩ := bind_ok h
    obtain ⟨st1, hst1, h⟩ := bind_ok h
    try simp only [lift, bind_tc_ok] at h
    have s1 := U64.checked_add_bv_spec st1 length
    cases ho1 : U64.checked_add st1 length with
    | none => simp [ho1] at h
    | some e1 =>
      rw [ho1] at s1
      obtain ⟨-, he1, -⟩ := s1
      simp only [ho1, hL, bind_tc_ok] at h
      split_ifs at h with hgt
      · simp at h
      simp only [ok.injEq, Option.some.injEq, Prod.mk.injEq] at h
      obtain ⟨hs, he⟩ := h
      subst hs; subst he
      have hle : e1.val ≤ 2 ^ 32 := by
        have := mt (UScalar.lt_equiv _ _).2 hgt; simpa using this
      unfold hardware.broker.confine.iova_space.touches_interrupt_window at hb1
      simp only [lift, bind_tc_ok, ho] at hb1
      split_ifs at hst1 with hb
      · simp only [ok.injEq] at hst1
        have hv : st1.val = 4277141504 := by rw [← hst1, cE]
        have hlt : st.val < 4277141504 := by
          split_ifs at hb1 with hw
          · simp only [UScalar.lt_equiv, cE] at hw; omega
          · simp only [ok.injEq] at hb1; rw [← hb1] at hb; cases hb
        refine ⟨by omega, by omega, he1, hle, Or.inr (by omega)⟩
      · simp only [ok.injEq] at hst1; subst hst1
        refine ⟨hst'.1, hst'.2, he1, hle, ?_⟩
        split_ifs at hb1 with hw
        · simp only [ok.injEq] at hb1; subst hb1
          simp only [decide_eq_true_eq, UScalar.lt_equiv, cS, gt_iff_lt] at hb
          left; omega
        · right; simp only [UScalar.lt_equiv, cE] at hw; omega

#print axioms NonosExtraction.IovaPlace.place_is_clear

end NonosExtraction.IovaPlace
