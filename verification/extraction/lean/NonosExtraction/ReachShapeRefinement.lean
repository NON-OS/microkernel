/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**`Ipc::reach` and `Ipc::reset` keep `IpcShape` for any thread (F-6).**
`reach` grows every per-thread vector to one past the thread with entries
that name no thread (`reach_ok`); `len_grown` gives the new lengths, so the
vectors keep one length and every head, tail, link and owed reply still
names a thread (`reach_shape`). `reset` is `reach` and then the reset of a
thread the vectors hold (`reset_shape_any`), where `reset_shape` needed the
thread to be held already.
-/

import NonosExtraction.CapCoreThreadVecRefinement
import NonosExtraction.CapCoreResetShapeRefinement
import NonosExtraction.CapCoreClosePostRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem len_grown {α : Type} {v l : List α} {n : Nat} {x : α}
    (h : ∀ q, v[q]? = grown l n x q) : v.length = max l.length n := by
  apply Nat.le_antisymm
  · by_contra hc
    have := h (max l.length n)
    rw [List.getElem?_eq_getElem (by omega)] at this
    unfold grown at this; rw [if_neg (by omega), if_neg (by omega)] at this; cases this
  · by_contra hc
    have := h v.length
    rw [List.getElem?_eq_none (Nat.le_refl _)] at this
    unfold grown at this
    split at this
    · rename_i hq; rw [List.getElem?_eq_getElem hq] at this; cases this
    · rw [if_pos (by omega)] at this; cases this

theorem grown_some_name {l : List (Option Std.U32)} {n q : Nat} {x : Std.U32} (k : Nat)
    (hl : ∀ (q : Nat) (x : Std.U32), l[q]? = some (some x) → x.val < k) (h : grown l n none q = some (some x)) :
    x.val < k := by
  unfold grown at h; split at h
  · exact hl q x h
  · split at h <;> cases h

/-- **`reach` keeps `IpcShape`.** -/
theorem reach_shape (ipc r : Ipc) (p : Std.U32) (S : IpcShape ipc)
    (e : capabilities.core.ipc.types.Ipc.reach ipc p = ok r) :
    IpcShape r ∧ r.th.val.length = max ipc.th.val.length (p.val + 1) := by
  obtain ⟨hq, hth, hsp, hnx, hin, hre⟩ := reach_ok ipc p S r e
  have L0 := len_grown hth
  have L1 := len_grown hsp
  have L2 := len_grown hnx
  have L3 := len_grown hin
  have L4 := len_grown hre
  have s1 : ipc.th.val.length = ipc.space.val.length := S.space
  have s2 : ipc.th.val.length = ipc.inbox.val.length := S.inbox
  have s3 : ipc.th.val.length = ipc.reply_to.val.length := S.reply
  have s4 : ipc.th.val.length = ipc.next.val.length := S.next
  have mono : ipc.th.val.length ≤ r.th.val.length := by rw [L0]; omega
  refine ⟨⟨?_, ?_, ?_, fun i q hi x hx => ?_, fun k q hk => ?_, ?_,
    fun i q hi x hx => ?_, fun k x hk => ?_⟩, L0⟩
  · show r.th.val.length = r.space.val.length; rw [L0, L1, s1]
  · show r.th.val.length = r.inbox.val.length; rw [L0, L3, s2]
  · show r.th.val.length = r.reply_to.val.length; rw [L0, L4, s3]
  · rw [hq] at hi
    exact Nat.lt_of_lt_of_le (S.qheads i q hi x hx) mono
  · rw [hre k] at hk
    exact Nat.lt_of_lt_of_le (grown_some_name _ (fun a b hb => S.owed a b hb) hk) mono
  · show r.th.val.length = r.next.val.length; rw [L0, L2, s4]
  · rw [hq] at hi
    exact Nat.lt_of_lt_of_le (S.qtails i q hi x hx) mono
  · rw [hnx k] at hk
    exact Nat.lt_of_lt_of_le (grown_some_name _ (fun a b hb => S.links a b hb) hk) mono

/-- **`reset` keeps `IpcShape`, for a thread the vectors hold or not.** -/
theorem reset_shape_any (ipc r : Ipc) (p : Std.U32) (S : IpcShape ipc)
    (e : capabilities.core.ipc.types.Ipc.reset ipc p = ok r) :
    IpcShape r ∧ r.th.val.length = max ipc.th.val.length (p.val + 1) := by
  have e0 := e
  unfold capabilities.core.ipc.types.Ipc.reset at e
  obtain ⟨s1, e1, e⟩ := bind_ok_inv e
  obtain ⟨S1, L1⟩ := reach_shape ipc s1 p S e1
  have hp : p.val < s1.th.val.length := by rw [L1]; omega
  have e2 : capabilities.core.ipc.types.Ipc.reset s1 p = ok r := by
    unfold capabilities.core.ipc.types.Ipc.reset; rw [reach_noop s1 p hp]; exact e
  obtain ⟨_, r2, _⟩ := reset_ok2 s1 p r hp e2
  exact ⟨reset_shape s1 r p S1 hp e2, by rw [r2, List.length_set, L1]⟩

#print axioms reach_shape
#print axioms reset_shape_any

end NonosExtraction.CapCoreView
