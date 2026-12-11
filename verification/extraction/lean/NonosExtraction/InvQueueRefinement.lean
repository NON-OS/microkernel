/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The VT-d invalidation queue ring arithmetic, on the extracted code of
`src/arch/x86_64/iommu/regs/offsets/queue.rs`.

The queue is a ring of 256 descriptors; the hardware consumes at the head, the
kernel produces at the tail. The theorems, for indices inside the ring:

- `queue_next` never fails and moves to the next slot, wrapping at 256;
- `queue_free` never fails and counts the slots the kernel may fill: one less
  than the gap from tail round to head, so an empty queue has 255 and the tail
  never catches the head. Filling that many slots from the tail ends one slot
  behind the head.
-/

import NonosExtraction.OffsetsQueue

open Aeneas Aeneas.Std Result
open nonos_x_offsets_queue

set_option linter.hashCommand false

namespace NonosExtraction.InvQueue

private theorem entries : queue.QUEUE_ENTRIES.val = 256 := by unfold queue.QUEUE_ENTRIES; rfl

private theorem u16_max : UScalar.max .U16 = 65535 := by
  rw [UScalar.max_UScalarTy_U16_eq, U16.max_eq]

/-- **The next slot, wrapping at the end of the ring.** -/
theorem queue_next_wraps (index : Std.U16) (h : index.val < 256) :
    ∃ r, queue.queue_next index = ok r ∧ r.val = (index.val + 1) % 256 ∧ r.val < 256 := by
  obtain ⟨i, hi, hiv⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := index) (y := 1#u16) (by rw [u16_max]; simp; omega))
  obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
    (UScalar.rem_spec i (y := queue.QUEUE_ENTRIES) (by rw [entries]; decide))
  refine ⟨r, by unfold queue.queue_next; simp only [hi, bind_tc_ok, hr], ?_, ?_⟩
  · rw [hrv, hiv, entries]; rfl
  · rw [hrv, entries]; exact Nat.mod_lt _ (by decide)

/-- **The free slots: the gap from tail to head, less one.** -/
theorem queue_free_counts (head tail : Std.U16) (hh : head.val < 256) (ht : tail.val < 256) :
    ∃ r, queue.queue_free head tail = ok r ∧ r.val = (head.val + 255 - tail.val) % 256 ∧
      (tail.val + r.val + 1) % 256 = head.val := by
  obtain ⟨i, hi, hiv⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := head) (y := queue.QUEUE_ENTRIES) (by rw [u16_max, entries]; omega))
  rw [entries] at hiv
  obtain ⟨j, hj, hjv, -⟩ := WP.spec_imp_exists
    (UScalar.sub_spec (x := i) (y := tail) (by omega))
  obtain ⟨k, hk, hkv, -⟩ := WP.spec_imp_exists
    (UScalar.sub_spec (x := j) (y := 1#u16) (by simp; omega))
  simp only [show (1#u16 : Std.U16).val = 1 from rfl] at hkv
  obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
    (UScalar.rem_spec k (y := queue.QUEUE_ENTRIES) (by rw [entries]; decide))
  have hv : r.val = (head.val + 255 - tail.val) % 256 := by
    rw [hrv, hkv, hjv, hiv, entries]; congr 1; omega
  refine ⟨r, by unfold queue.queue_free; simp only [hi, hj, hk, bind_tc_ok, hr], hv, ?_⟩
  rw [hv]; omega

#print axioms NonosExtraction.InvQueue.queue_next_wraps
#print axioms NonosExtraction.InvQueue.queue_free_counts

end NonosExtraction.InvQueue
