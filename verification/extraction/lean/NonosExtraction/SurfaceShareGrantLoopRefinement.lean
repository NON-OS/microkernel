/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The loop of `grant` in `src/kernel_core/surface_registry/share/rights_rule.rs`,
on its extracted code: one pass over the list counts the receivers of the
handle (`hits`) and finds the first entry naming the same handle and process
(`Found`). `SurfaceShareGrantRefinement.lean` builds the rule on it.-/

import NonosExtraction.ModKernelCoreSurfaceRegistryShareRightsRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_kernel_core_surface_registry_share_rights_rule

set_option linter.hashCommand false

namespace NonosExtraction.SurfaceShareGrant

abbrev Right := kernel_core.surface_registry.share.rights_rule.Right

/-- The receivers `l` records for handle `h`. -/
def hits (h : Std.U64) (l : List Right) : Nat := l.countP (fun r => r.handle = h)

/-- Entry `j` of `l` names the same handle and process as `x`. -/
def MatchAt (l : List Right) (x : Right) (j : Nat) : Prop :=
  ∃ r, l[j]? = some r ∧ r.handle = x.handle ∧ r.pid = x.pid

/-- What the loop has found after looking at the first `k` entries. -/
def Found (l : List Right) (x : Right) (k : Nat) (s : Option Std.Usize) : Prop :=
  (s = none → ∀ j < k, ¬ MatchAt l x j) ∧
  (∀ i, s = some i → i.val < k ∧ MatchAt l x i.val ∧ ∀ j < i.val, ¬ MatchAt l x j)

theorem hits_take_succ (h : Std.U64) (l : List Right) (k : Nat) (hk : k < l.length) :
    hits h (l.take (k + 1)) = hits h (l.take k) + if l[k].handle = h then 1 else 0 := by
  unfold hits
  rw [List.take_add_one, List.getElem?_eq_getElem hk, Option.toList_some, List.countP_append]
  simp [List.countP_cons]

theorem hits_le (h : Std.U64) (l : List Right) (k : Nat) : hits h (l.take k) ≤ k := by
  unfold hits
  exact le_trans (List.countP_le_length) (by simp)

theorem matchAt_iff (l : List Right) (x : Right) (k : Nat) (hk : k < l.length) :
    MatchAt l x k ↔ l[k].handle = x.handle ∧ l[k].pid = x.pid := by
  unfold MatchAt
  rw [List.getElem?_eq_getElem hk]
  simp

/-- One more entry looked at, and no new find. -/
theorem found_succ {l : List Right} {x : Right} {k : Nat} {s : Option Std.Usize}
    (hs : Found l x k s) (h : s = none → ¬ MatchAt l x k) : Found l x (k + 1) s := by
  refine ⟨fun hn j hj => ?_, fun i hi => ?_⟩
  · rcases Nat.lt_succ_iff_lt_or_eq.mp hj with hj | hj
    · exact hs.1 hn j hj
    · subst hj; exact h hn
  · obtain ⟨h1, h2, h3⟩ := hs.2 i hi
    exact ⟨by omega, h2, h3⟩

/-- The first find, at entry `k`. -/
theorem found_hit {l : List Right} {x : Right} {k : Std.Usize} {s : Option Std.Usize}
    (hs : Found l x k.val s) (hn : s = none) (hm : MatchAt l x k.val) :
    Found l x (k.val + 1) (some k) := by
  unfold Found
  refine ⟨fun h => absurd h (by simp), fun i hi => ?_⟩
  obtain rfl := Option.some.inj hi
  exact ⟨by omega, hm, fun j hj => hs.1 hn j hj⟩

theorem grant_loop_spec (rights : alloc.vec.Vec Right) (right : Right) :
    kernel_core.surface_registry.share.rights_rule.grant_loop rights right none 0#usize 0#usize
      ⦃ r => r.1 = right ∧ r.2.2.val = hits right.handle rights.val ∧
        Found rights.val right rights.length r.2.1 ⦄ := by
  unfold kernel_core.surface_registry.share.rights_rule.grant_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Right × Option Std.Usize × Std.Usize × Std.Usize) =>
      rights.length + 1 - st.2.2.2.val)
    (inv := fun (st : Right × Option Std.Usize × Std.Usize × Std.Usize) =>
      st.1 = right ∧ st.2.2.2.val ≤ rights.length ∧
      st.2.2.1.val = hits right.handle (rights.val.take st.2.2.2.val) ∧
      Found rights.val right st.2.2.2.val st.2.1)
  · rintro ⟨r1, s, n, k⟩ ⟨hr, hk, hn, hs⟩
    simp only at hr hk hn hs
    subst hr
    unfold kernel_core.surface_registry.share.rights_rule.grant_loop.body
    have hnk : n.val ≤ k.val := hn ▸ hits_le _ _ _
    step*
    · have hkl : k.val < rights.length := by scalar_tac
      have htk := hits_take_succ r1.handle rights.val k.val hkl
      split <;> (try split) <;> (try split) <;> step* <;> (try split) <;> step* <;>
        (refine ⟨by scalar_tac, ?_, ?_, by scalar_tac⟩) <;>
        (try (rw [i2_post]))
      all_goals first
        | (rw [htk, ← r_post]; split <;> simp_all)
        | (apply found_hit hs (by simp_all) ((matchAt_iff _ _ _ hkl).mpr (by rw [← r_post]; simp_all)))
        | (apply found_succ hs; intro hn0; rw [matchAt_iff _ _ _ hkl, ← r_post]; simp_all)
    · have he : k.val = rights.length := by scalar_tac
      rw [he] at hn hs
      rw [List.take_of_length_le (by simp)] at hn
      exact ⟨hn, hs⟩
  · refine ⟨rfl, by simp, by simp [hits], fun _ j hj => absurd hj (by simp), ?_⟩
    intro i hi; cases hi

end NonosExtraction.SurfaceShareGrant
