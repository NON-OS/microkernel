/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The ring of Hyper-V SynIC messages waiting for the VMBus core, on the
extracted code of `src/arch/x86_64/hypervisor/hv/ring.rs`.

Messages are copied out of the SynIC slot in interrupt context and read later
by the VMBus core. A push that panicked would take the CPU down inside the
interrupt; one that overwrote an unread message would lose a host message.
The theorems: while the head is a slot index and the length at most the 32
slots, `push` never fails, refuses only when the ring is full and otherwise
adds exactly one message, and `pop` never fails, returns a message exactly
when the ring holds one and then removes exactly one; both keep head and
length in range.
-/

import NonosExtraction.ModArchX8664HypervisorHvRing.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_hypervisor_hv_ring

set_option linter.hashCommand false

namespace NonosExtraction.SynicRing

/-- Head is a slot index and the length at most the slot count. -/
def Inv (r : arch.x86_64.hypervisor.hv.ring.Ring) : Prop :=
  r.head.val < 32 ∧ r.len.val ≤ 32

private theorem slots : arch.x86_64.hypervisor.hv.ring.RING_SLOTS.val = 32 := by
  unfold arch.x86_64.hypervisor.hv.ring.RING_SLOTS; rfl

/-- **A push refuses only a full ring and otherwise adds one message.** -/
theorem push_keeps (r : arch.x86_64.hypervisor.hv.ring.Ring) (m : Array Std.U8 256#usize)
    (hi : Inv r) :
    ∃ b r', arch.x86_64.hypervisor.hv.ring.Ring.push r m = ok (b, r') ∧ Inv r' ∧
      (b = true ↔ r.len.val < 32) ∧ r'.head = r.head ∧
      r'.len.val = (if b then r.len.val + 1 else r.len.val) := by
  obtain ⟨hh, hl⟩ := hi
  unfold arch.x86_64.hypervisor.hv.ring.Ring.push
  by_cases hf : r.len = arch.x86_64.hypervisor.hv.ring.RING_SLOTS
  · have : r.len.val = 32 := by rw [hf, slots]
    exact ⟨false, r, by simp [hf], ⟨hh, hl⟩, by simp; omega, rfl, by simp⟩
  · have hlt : r.len.val < 32 := by
      have : r.len.val ≠ 32 := fun e => hf (UScalar.eq_of_val_eq (by rw [e, slots]))
      omega
    simp only [hf, if_false]
    obtain ⟨i, hi, hiv⟩ := WP.spec_imp_exists
      (UScalar.add_spec (x := r.head) (y := r.len) (by scalar_tac))
    obtain ⟨i1, hi1, hi1v⟩ := WP.spec_imp_exists
      (UScalar.rem_spec i (y := arch.x86_64.hypervisor.hv.ring.RING_SLOTS) (by rw [slots]; decide))
    rw [slots] at hi1v
    obtain ⟨a, ha, -⟩ := WP.spec_imp_exists
      (Array.update_spec r.slots i1 m (by simp; omega))
    obtain ⟨i2, hi2, hi2v⟩ := WP.spec_imp_exists
      (UScalar.add_spec (x := r.len) (y := 1#usize) (by scalar_tac))
    simp only [hi, hi1, ha, hi2, bind_tc_ok]
    refine ⟨true, _, rfl, ⟨hh, ?_⟩, by simp [hlt], rfl, ?_⟩ <;> simp [hi2v]; omega

/-- **A pop returns a message exactly when the ring holds one, and removes it.** -/
theorem pop_keeps (r : arch.x86_64.hypervisor.hv.ring.Ring) (hi : Inv r) :
    ∃ o r', arch.x86_64.hypervisor.hv.ring.Ring.pop r = ok (o, r') ∧ Inv r' ∧
      (o.isSome ↔ 0 < r.len.val) ∧
      (o = none → r' = r) ∧
      (o.isSome → o = r.slots.val[r.head.val]? ∧ r'.len.val = r.len.val - 1 ∧
        r'.head.val = (r.head.val + 1) % 32) := by
  obtain ⟨hh, hl⟩ := hi
  unfold arch.x86_64.hypervisor.hv.ring.Ring.pop
  by_cases hz : r.len = 0#usize
  · have : r.len.val = 0 := by rw [hz]; rfl
    exact ⟨none, r, by simp [hz], ⟨hh, hl⟩, by simp; omega, fun _ => rfl, by simp⟩
  · have hpos : 0 < r.len.val := by
      have : r.len.val ≠ 0 := fun e => hz (UScalar.eq_of_val_eq (by rw [e]; rfl))
      omega
    simp only [hz, if_false]
    obtain ⟨x, hx, hxv⟩ := WP.spec_imp_exists (Array.index_usize_spec r.slots r.head (by simp; omega))
    obtain ⟨i, hi, hiv⟩ := WP.spec_imp_exists
      (UScalar.add_spec (x := r.head) (y := 1#usize) (by scalar_tac))
    obtain ⟨i1, hi1, hi1v⟩ := WP.spec_imp_exists
      (UScalar.rem_spec i (y := arch.x86_64.hypervisor.hv.ring.RING_SLOTS) (by rw [slots]; decide))
    rw [slots] at hi1v
    obtain ⟨i2, hi2, hi2v⟩ := WP.spec_imp_exists
      (UScalar.sub_spec (x := r.len) (y := 1#usize) (by simp; omega))
    simp only [hx, hi, hi1, hi2, bind_tc_ok]
    refine ⟨some x, _, rfl, ⟨?_, ?_⟩, by simp [hpos], by simp, fun _ => ⟨?_, ?_, ?_⟩⟩
    · simp [hi1v]; omega
    · simp [hi2v]; omega
    · rw [hxv]; simp
    · simp [hi2v]
    · simp [hi1v, hiv]

#print axioms NonosExtraction.SynicRing.push_keeps
#print axioms NonosExtraction.SynicRing.pop_keeps

end NonosExtraction.SynicRing
