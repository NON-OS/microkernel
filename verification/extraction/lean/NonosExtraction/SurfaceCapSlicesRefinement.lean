/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Surface slices cover the range exactly (E2).** `cap::slices(base, len,
max)` maps the closure `|i| (base + i * max, min(len - i * max, max))` over
`0..div_ceil(len, max)`.
* `slice_spec`: on the extracted closure, for `i` with `i * max < len` and
  `base + len < 2^64`, the call never fails and returns exactly that pair.
* `count_spec`: the extracted `div_ceil` is `⌈len / max⌉`.
* `slices_tile`: those pairs, for `i < ⌈len / max⌉`, are each non-empty and
  at most `max` long, each ends where the next begins, the first begins at
  `base`, and their lengths sum to `len`.
`Range::map` is opaque in the extraction (an axiom of `FunsExternal`), so
that the iterator yields the values of the closure for `0..n` in order is its
documented semantics, not a theorem here.
-/

import NonosExtraction.ModSyscallDispatchRouterSurfaceHandlersCap.Funs
import NonosExtraction.Std.Tactic

open Aeneas Aeneas.Std Result
open nonos_m_syscall_dispatch_router_surface_handlers_cap

set_option linter.hashCommand false

namespace NonosExtraction.SurfaceCapSlices

/-- Slice `i`: where it starts and how long it is. -/
def sl (base len max i : Nat) : Nat × Nat := (base + i * max, min (len - i * max) max)

/-- **The closure computes slice `i`.** -/
theorem slice_spec (base len max i : Std.U64) (hb : base.val + len.val < 2 ^ 64)
    (hi : i.val * max.val < len.val) :
    syscall.dispatch.router.surface_handlers.cap.slices.closure.Insts.CoreOpsFunctionFnMutTupleU64PairU64U64.call_mut
      (max, base, len) i ⦃ r => r.1.1.val = (sl base.val len.val max.val i.val).1 ∧
        r.1.2.val = (sl base.val len.val max.val i.val).2 ⦄ := by
  unfold syscall.dispatch.router.surface_handlers.cap.slices.closure.Insts.CoreOpsFunctionFnMutTupleU64PairU64U64.call_mut
  have hlen : len.val < 2 ^ 64 := by omega
  step*
  simp only [sl, core.cmp.impls.OrdU64.min] at *
  refine ⟨by omega, ?_⟩
  rw [i5_post]
  split
  · rename_i hc
    have : i4.val < max.val := hc
    omega
  · rename_i hc
    have : ¬ i4.val < max.val := hc
    omega

/-- **The count is `⌈len / max⌉`.** -/
theorem count_spec (len max : Std.U64) (hm : max.val ≠ 0) :
    core.num.U64.div_ceil len max ⦃ n => n.val = (len.val + max.val - 1) / max.val ⦄ := by
  unfold core.num.U64.div_ceil NonosExtraction.Std.divCeil
  rw [if_neg hm]
  simp only [WP.spec_ok]
  have hl : len.val < 2 ^ 64 := len.hBounds
  have hlt : (len.val + max.val - 1) / max.val < 2 ^ 64 :=
    (Nat.div_lt_iff_lt_mul (Nat.pos_of_ne_zero hm)).2 (by
      have : 1 ≤ max.val := Nat.pos_of_ne_zero hm
      have : 2 ^ 64 * 1 ≤ 2 ^ 64 * max.val := Nat.mul_le_mul_left _ this
      omega)
  show (BitVec.ofNat 64 _).toNat = _
  rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt hlt]

theorem sum_min (len max : Nat) : ∀ k,
    ((List.range k).map (fun i => (sl 0 len max i).2)).sum = min len (k * max)
  | 0 => by simp
  | k + 1 => by
    rw [List.range_succ, List.map_append, List.sum_append, sum_min len max k]
    simp only [List.map_cons, List.map_nil, List.sum_cons, List.sum_nil, sl, Nat.succ_mul]
    omega

/-- **The slices tile the range.** -/
theorem slices_tile (base len max n : Nat) (hm : 0 < max) (hn : n = (len + max - 1) / max) :
    (∀ i < n, 0 < (sl base len max i).2 ∧ (sl base len max i).2 ≤ max) ∧
    (∀ i, i + 1 < n → (sl base len max i).1 + (sl base len max i).2 = (sl base len max (i + 1)).1) ∧
    (0 < n → (sl base len max 0).1 = base) ∧
    ((List.range n).map (fun i => (sl base len max i).2)).sum = len := by
  have dm := Nat.div_add_mod (len + max - 1) max
  have ml := Nat.mod_lt (len + max - 1) hm
  rw [← hn] at dm
  have hge : len ≤ n * max := by rw [Nat.mul_comm] at dm; omega
  have hin : ∀ i, i < n → i * max < len := by
    intro i hi
    have : (i + 1) * max ≤ n * max := Nat.mul_le_mul_right _ hi
    rw [Nat.succ_mul, Nat.mul_comm max n] at *
    omega
  refine ⟨fun i hi => ?_, fun i hi => ?_, fun _ => by simp [sl], ?_⟩
  · have := hin i hi; simp only [sl]; omega
  · have := hin (i + 1) hi
    simp only [sl, Nat.succ_mul] at this ⊢
    omega
  · have e : ((List.range n).map (fun i => (sl base len max i).2)) =
        ((List.range n).map (fun i => (sl 0 len max i).2)) := rfl
    rw [e, sum_min]; omega

#print axioms slice_spec
#print axioms count_spec
#print axioms slices_tile

end NonosExtraction.SurfaceCapSlices
