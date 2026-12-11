/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The per-process object quota, on the extracted code of
`src/capabilities/core/quota.rs` (formal/proof-targets-spec.md, F5).
-/

import NonosExtraction.ModCapabilitiesCoreQuota.Funs

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_quota

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreQuota

/-- A count by pid, read as `of` reads it: zero past the end. -/
def ofL (c : List Std.U32) (p : Nat) : Nat := (c[p]?.map (·.val)).getD 0

theorem limit_for_spec (mask : Std.U64) :
    ∃ l, capabilities.core.quota.limit_for mask = ok l ∧
      (l.val = 1024 ∨ l.val = 64) := by
  unfold capabilities.core.quota.limit_for
  obtain ⟨z, hz, -⟩ := WP.spec_imp_exists
    (U64.ShiftRight_spec mask capabilities.core.quota.REGISTER_SERVICE
      (by simp [capabilities.core.quota.REGISTER_SERVICE]))
  simp only [hz, bind_tc_ok, lift]
  split
  · exact ⟨_, rfl, Or.inl (by simp [capabilities.core.quota.SERVICE_LIMIT])⟩
  · exact ⟨_, rfl, Or.inr (by simp [capabilities.core.quota.DEFAULT_LIMIT])⟩

theorem of_spec (q : capabilities.core.quota.Quota) (pid : Std.U32) :
    ∃ r, q.of pid = ok r ∧ r.val = ofL q.count.val pid.val := by
  unfold capabilities.core.quota.Quota.of
  simp [core.slice.Slice.get, alloc.vec.Vec.deref, core.option.OptionShared0T.copied, ofL]
  refine ⟨_, rfl, ?_⟩
  have hc : (UScalar.cast UScalarTy.Usize pid).val = pid.val := by
    simp
  rw [hc]
  cases h : (↑q.count : List Std.U32)[pid.val]? <;> simp [core.option.Option.unwrap_or]

/-- Who made object `j`, as a pid value; `NONE` past the end. -/
def makerL (m : List Std.U32) (j : Nat) : Nat := (m[j]?.map (·.val)).getD U32.max

theorem room_spec (q : capabilities.core.quota.Quota) (pid limit : Std.U32) :
    ∃ b, q.room pid limit = ok b ∧ (b = true ↔ ofL q.count.val pid.val < limit.val) := by
  obtain ⟨r, hr, hv⟩ := of_spec q pid
  unfold capabilities.core.quota.Quota.room
  simp only [hr, bind_tc_ok]
  refine ⟨_, rfl, ?_⟩
  rw [← hv]; simp

theorem resize_getD {α : Type} (l : List α) (n : Nat) (x : α) (h : l.length ≤ n) (j : Nat) :
    ((l.resize n x)[j]?).getD x = (l[j]?).getD x := by
  unfold List.resize
  simp only [ge_iff_le, Nat.zero_le, if_true, List.take_of_length_le h]
  by_cases hj : j < l.length
  · rw [List.getElem?_append_left hj]
  · rw [List.getElem?_append_right (by omega), List.getElem?_eq_none (l := l) (by omega)]
    simp only [List.getElem?_replicate]
    split <;> rfl

theorem grow_spec (m : alloc.vec.Vec Std.U32) (i : Std.Usize) (d : Std.U32)
    (hi : i.val + 1 ≤ Usize.max) :
    (if m.len ≤ i then do
        let i2 ← i + 1#usize
        alloc.vec.Vec.resize core.clone.CloneU32 m i2 d
      else ok m) ⦃ v => i.val < v.length ∧ ∀ j : Nat, (v.val[j]?).getD d = (m.val[j]?).getD d ⦄ := by
  split
  · rename_i h
    step*
    refine ⟨?_, fun j => ?_⟩
    · rw [alloc.vec.Vec.length, v_post, List.resize_length]; scalar_tac
    · rw [v_post]; exact resize_getD _ _ _ (by scalar_tac) j
  · rename_i h
    simp only [WP.spec_ok]
    exact ⟨by scalar_tac, fun _ => by first | rfl | trivial⟩

theorem grow_pid_spec (m : alloc.vec.Vec Std.U32) (pid : Std.U32) (i3 : Std.Usize)
    (h3 : i3 = UScalar.cast UScalarTy.Usize pid) (hp : pid.val + 1 ≤ Usize.max) :
    (if m.len ≤ i3 then do
        let i4 ← lift (UScalar.cast UScalarTy.Usize pid)
        let i5 ← i4 + 1#usize
        alloc.vec.Vec.resize core.clone.CloneU32 m i5 0#u32
      else ok m) ⦃ v => pid.val < v.length ∧
        ∀ j : Nat, (v.val[j]?).getD 0#u32 = (m.val[j]?).getD 0#u32 ⦄ := by
  have hc : (UScalar.cast UScalarTy.Usize pid).val = pid.val := by simp
  split
  · rename_i h
    step*
    refine ⟨?_, fun j => ?_⟩
    · rw [alloc.vec.Vec.length, v_post, List.resize_length]; scalar_tac
    · rw [v_post]; exact resize_getD _ _ _ (by scalar_tac) j
  · rename_i h
    simp only [WP.spec_ok]
    exact ⟨by rw [h3] at h; scalar_tac, fun _ => by first | rfl | trivial⟩

theorem ofL_eq (c : List Std.U32) (p : Nat) : ofL c p = ((c[p]?).getD 0#u32).val := by
  unfold ofL; cases c[p]? <;> simp

theorem none_val : capabilities.core.quota.NONE.val = U32.max := by
  unfold capabilities.core.quota.NONE
  simp [core.num.U32.MAX]
  have : U32.rMax = 4294967295 := rfl
  rw [this]; scalar_tac

theorem makerL_eq (m : List Std.U32) (j : Nat) :
    makerL m j = ((m[j]?).getD capabilities.core.quota.NONE).val := by
  unfold makerL; cases m[j]? <;> simp [none_val]

theorem charge_spec (q : capabilities.core.quota.Quota) (pid : Std.U32) (i : Std.Usize)
    (hi : i.val + 1 ≤ Usize.max) (hp : pid.val + 1 ≤ Usize.max)
    (hc : ofL q.count.val pid.val + 1 ≤ U32.max) :
    q.charge pid i ⦃ q' =>
      (∀ j, makerL q'.maker.val j = if j = i.val then pid.val else makerL q.maker.val j) ∧
      (∀ p, ofL q'.count.val p = if p = pid.val then ofL q.count.val p + 1
        else ofL q.count.val p) ⦄ := by
  unfold capabilities.core.quota.Quota.charge
  dsimp only
  step with grow_spec
  step*
  step with grow_pid_spec
  step*
  case hmax =>
    simp [i4_post] at i5_post1 ⊢
    have h5 : (v1.val)[pid.val]? = some i5 := by rw [i5_post1]; simp
    have e := v1_post2 pid.val
    rw [h5, Option.getD_some] at e
    rw [e, ← ofL_eq]; omega
  have hi4 : i4.val = pid.val := by rw [i4_post]; simp
  refine ⟨fun j => ?_, fun p => ?_⟩
  · rw [__post2, makerL_eq, makerL_eq, ← v_post2 j]
    simp only [alloc.vec.Vec.set_val_eq, List.getElem?_set]
    by_cases hj : j = i.val
    · subst hj; simp [v_post1]
    · simp [hj, Ne.symm hj]
  · rw [i5_post2, ofL_eq, ofL_eq, ← v1_post2 p]
    simp only [alloc.vec.Vec.set_val_eq, List.getElem?_set, hi4]
    by_cases hp' : p = pid.val
    · subst hp'
      simp [i4_post] at i5_post1
      simp [v1_post1, i6_post, i5_post1]
    · simp [hp', Ne.symm hp']

theorem set_opt_none {α : Type} : ∀ (l : List α) (i : Nat), l.set_opt i none = l
  | [], _ => rfl
  | _ :: l, i => by cases i <;> simp [List.set_opt, set_opt_none l]

theorem set_opt_some {α : Type} (x : α) : ∀ (l : List α) (i : Nat), l.set_opt i (some x) = l.set i x
  | [], _ => rfl
  | _ :: l, i => by cases i <;> simp [List.set_opt, set_opt_some x l]

theorem makerL_set (l : List Std.U32) (i : Nat) (hi : i < l.length) (j : Nat) :
    makerL (l.set i capabilities.core.quota.NONE) j = if j = i then U32.max else makerL l j := by
  unfold makerL
  rw [List.getElem?_set]
  by_cases h : j = i
  · subst h; simp [hi, none_val]
  · simp [h, Ne.symm h]

theorem sat_sub_one (c : Std.U32) : (core.num.U32.saturating_sub c 1#u32).val = c.val - 1 := by
  simp only [core.num.U32.saturating_sub, UScalar.saturating_sub]
  have h1 : c.val < 2 ^ 32 := by scalar_tac
  simp only [UScalarTy.numBits]
  simp
  show (BitVec.ofNat 32 (c.val - 1)).toNat = c.val - 1
  rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]

/-- **`release` frees object `i`**: it names no maker any more, and its
    maker count drops by one; no other count moves. -/
theorem release_spec (q : capabilities.core.quota.Quota) (i : Std.Usize) :
    q.release i ⦃ q' =>
      (∀ j, makerL q'.maker.val j = if j = i.val then U32.max else makerL q.maker.val j) ∧
      (∀ p, p ≠ U32.max → ofL q'.count.val p =
        if p = makerL q.maker.val i.val then ofL q.count.val p - 1 else ofL q.count.val p) ⦄ := by
  unfold capabilities.core.quota.Quota.release
  simp only [lift, bind_tc_ok, alloc.vec.Vec.deref_mut, core.slice.Slice.get_mut,
    core.slice.index.Usize.get_mut, core.mem.replace]
  rcases hm : (q.maker.val)[i.val]? with _ | m
  · have hn : makerL q.maker.val i.val = U32.max := by simp [makerL, hm]
    simp [hm, Slice.set_opt_val_eq, set_opt_none]
    exact ⟨hn, fun p hp hpe => absurd (hpe.trans hn) hp⟩
  · have hn : makerL q.maker.val i.val = m.val := by simp [makerL, hm]
    have hil : i.val < q.maker.val.length := by
      by_contra h; rw [List.getElem?_eq_none (by omega)] at hm; cases hm
    rcases hc' : (q.count.val)[m.val]? with _ | c
    all_goals simp [hm, hc', Slice.set_opt_val_eq, set_opt_none, set_opt_some]
    · refine ⟨makerL_set _ _ hil, fun p _ hpe => ?_⟩
      rw [hpe, hn]; simp [ofL, hc']
    · refine ⟨makerL_set _ _ hil, fun p _ => ?_⟩
      rw [hn]
      unfold ofL
      rw [List.getElem?_set]
      by_cases h : p = m.val
      · subst h
        have hml : m.val < q.count.val.length := by
          by_contra h; rw [List.getElem?_eq_none (by omega)] at hc'; cases hc'
        rw [List.getElem?_eq_getElem hml, Option.some_inj] at hc'
        simp [hml, sat_sub_one, hc']
      · simp [h, Ne.symm h]

theorem forget_loop_spec (v : alloc.vec.Vec Std.U32) (pid : Std.U32) :
    capabilities.core.quota.Quota.forget_loop v pid 0#usize ⦃ r =>
      ∀ j, makerL r.val j = if makerL v.val j = pid.val then U32.max else makerL v.val j ⦄ := by
  unfold capabilities.core.quota.Quota.forget_loop
  apply loop.spec_decr_nat
    (measure := fun (st : alloc.vec.Vec Std.U32 × Std.Usize) => v.length - st.2.val)
    (inv := fun (st : alloc.vec.Vec Std.U32 × Std.Usize) => st.2.val ≤ v.length ∧
      st.1.length = v.length ∧
      ∀ j, makerL st.1.val j =
        if j < st.2.val ∧ makerL v.val j = pid.val then U32.max else makerL v.val j)
  · rintro ⟨w, i⟩ ⟨hi, hl, hw⟩
    simp only at hi hl hw
    dsimp only
    unfold capabilities.core.quota.Quota.forget_loop.body
    step*
    · have hil : i.val < w.val.length := by scalar_tac
      have hwi : makerL w.val i.val = i2.val := by
        simp [makerL, i2_post, List.getElem?_eq_getElem hil]
      have hvi := hw i.val
      simp only [Nat.lt_irrefl, false_and, if_false] at hvi
      split
      · rename_i heq
        step*
        rcases x with ⟨a, back⟩
        simp only at x_post2
        subst x_post2
        step*
        refine ⟨by scalar_tac, by simp [hl], fun j => ?_, by scalar_tac⟩
        rw [alloc.vec.Vec.set_val_eq, makerL_set _ _ hil, hw j]
        by_cases hj : j = i.val
        · subst hj
          have : makerL v.val i.val = pid.val := by rw [← hvi, hwi, heq]
          simp [this]
          intro h; scalar_tac
        · have e : (j < i3.val) ↔ (j < i.val) := by scalar_tac
          simp [hj, e]
      · rename_i hne
        step*
        refine ⟨by scalar_tac, hl, fun j => ?_, by scalar_tac⟩
        rw [hw j]
        by_cases hj : j = i.val
        · subst hj
          have : makerL v.val i.val ≠ pid.val := by
            rw [← hvi, hwi]; intro h; exact hne (by scalar_tac)
          simp [this]
        · have e : (j < i3.val) ↔ (j < i.val) := by scalar_tac
          simp [e]
    · intro j
      rw [hw j]
      by_cases hj : j < v.length
      · have : j < i.val := by scalar_tac
        simp [this]
      · have h1 : makerL w.val j = U32.max := by
          simp [makerL, List.getElem?_eq_none (show w.val.length ≤ j by scalar_tac)]
        have h2 : makerL v.val j = U32.max := by
          simp [makerL, List.getElem?_eq_none (show v.val.length ≤ j by scalar_tac)]
        rw [← hw j, h1, h2]; split <;> rfl
  · simp

/-- **`forget` clears a pid**: its count is zero and no object names it as
    maker any more; every other count and maker is as it was. -/
theorem forget_spec (q : capabilities.core.quota.Quota) (pid : Std.U32) :
    q.forget pid ⦃ q' =>
      (∀ j, makerL q'.maker.val j =
        if makerL q.maker.val j = pid.val then U32.max else makerL q.maker.val j) ∧
      (∀ p, ofL q'.count.val p = if p = pid.val then 0 else ofL q.count.val p) ⦄ := by
  unfold capabilities.core.quota.Quota.forget
  simp only [lift, bind_tc_ok, alloc.vec.Vec.deref_mut, core.slice.Slice.get_mut,
    core.slice.index.Usize.get_mut]
  have hc : (UScalar.cast UScalarTy.Usize pid).val = pid.val := by simp
  rcases hm : (q.count.val)[pid.val]? with _ | c
  all_goals simp [hm]
  all_goals step with forget_loop_spec
  all_goals refine ⟨by assumption, fun p => ?_⟩
  all_goals simp only [Slice.set_opt_val_eq, set_opt_none, set_opt_some, hc]
  · by_cases h : p = pid.val
    · subst h; simp [ofL, hm]
    · simp [h]
  · unfold ofL
    rw [List.getElem?_set]
    have hpl : pid.val < q.count.val.length := by
      by_contra h; rw [List.getElem?_eq_none (by omega)] at hm; cases hm
    by_cases h : p = pid.val
    · subst h; simp [hpl]
    · simp [h, Ne.symm h]

/-! ### The count is the number of live objects each process made

    `cnt f N p` counts the objects below `N` whose maker is `p`. `Acc q N`:
    no object at or past `N` has a maker, and the count of every pid is the
    number of objects it made. `charge` on a free index, `release` and
    `forget` keep it, so `room` reads the true number of live objects a
    process made, and a make that `room` admits leaves it at most its
    limit. -/

def cnt (f : Nat → Nat) (N p : Nat) : Nat := ((List.range N).filter (fun j => f j = p)).length

theorem cnt_update (f g : Nat → Nat) (i : Nat) (x : Nat)
    (hg : ∀ j, g j = if j = i then x else f j) : ∀ (N p : Nat), i < N →
    cnt g N p + (if f i = p then 1 else 0) = cnt f N p + (if x = p then 1 else 0)
  | 0, _, h => by omega
  | N + 1, p, h => by
    unfold cnt
    simp only [List.range_succ, List.filter_append, List.length_append, List.filter_cons,
      List.filter_nil]
    by_cases hN : i = N
    · subst hN
      have e : (List.range i).filter (fun j => g j = p) = (List.range i).filter (fun j => f j = p) := by
        apply List.filter_congr
        intro j hj
        rw [hg j, if_neg (by simp at hj; omega)]
      rw [e, hg i, if_pos rfl]
      by_cases h1 : x = p <;> by_cases h2 : f i = p <;> simp [h1, h2]
    · have ih := cnt_update f g i x hg N p (by omega)
      unfold cnt at ih
      rw [hg N, if_neg (Ne.symm hN)]
      by_cases h2 : f N = p <;> simp [h2] <;> omega

/-- The ledger of the quota, over objects below `N`. -/
structure Acc (q : capabilities.core.quota.Quota) (N : Nat) : Prop where
  none_past : ∀ j, N ≤ j → makerL q.maker.val j = U32.max
  count : ∀ p, p ≠ U32.max → ofL q.count.val p = cnt (makerL q.maker.val) N p

/-- **A charge on a free index keeps the ledger.** -/
theorem charge_acc (q : capabilities.core.quota.Quota) (pid : Std.U32) (i : Std.Usize) (N : Nat)
    (A : Acc q N) (hN : i.val < N) (hfree : makerL q.maker.val i.val = U32.max)
    (hi : i.val + 1 ≤ Usize.max) (hp : pid.val + 1 ≤ Usize.max)
    (hc : ofL q.count.val pid.val + 1 ≤ U32.max) :
    q.charge pid i ⦃ q' => Acc q' N ∧ ofL q'.count.val pid.val = ofL q.count.val pid.val + 1 ⦄ := by
  have := charge_spec q pid i hi hp hc
  apply WP.spec_mono this
  rintro q' ⟨hm, hcnt⟩
  refine ⟨⟨fun j hj => ?_, fun p hp' => ?_⟩, by rw [hcnt, if_pos rfl]⟩
  · rw [hm j, if_neg (by omega)]; exact A.none_past j hj
  · have e := cnt_update (makerL q.maker.val) (makerL q'.maker.val) i.val pid.val hm N p hN
    rw [hfree, if_neg (Ne.symm hp')] at e
    rw [hcnt p, A.count p hp']
    split
    · subst p; simp at e; omega
    · rename_i h; simp [Ne.symm h] at e; omega

/-- **A release keeps the ledger.** -/
theorem release_acc (q : capabilities.core.quota.Quota) (i : Std.Usize) (N : Nat) (A : Acc q N) :
    q.release i ⦃ q' => Acc q' N ⦄ := by
  apply WP.spec_mono (release_spec q i)
  rintro q' ⟨hm, hcnt⟩
  refine ⟨fun j hj => ?_, fun p hp => ?_⟩
  · rw [hm j]; split
    · rfl
    · exact A.none_past j hj
  · rw [hcnt p hp, A.count p hp]
    by_cases hiN : i.val < N
    · have e := cnt_update (makerL q.maker.val) (makerL q'.maker.val) i.val U32.max hm N p hiN
      rw [if_neg (Ne.symm hp)] at e
      split
      · rename_i h; rw [if_pos h.symm] at e; omega
      · rename_i h; rw [if_neg (Ne.symm h)] at e; omega
    · have hmax := A.none_past i.val (by omega)
      rw [if_neg (by rw [hmax]; exact hp)]
      unfold cnt
      congr 1
      apply List.filter_congr
      intro j hj
      simp at hj
      rw [hm j, if_neg (by omega)]

/-- **A forget keeps the ledger.** -/
theorem forget_acc (q : capabilities.core.quota.Quota) (pid : Std.U32) (N : Nat) (A : Acc q N) :
    q.forget pid ⦃ q' => Acc q' N ∧ ofL q'.count.val pid.val = 0 ⦄ := by
  apply WP.spec_mono (forget_spec q pid)
  rintro q' ⟨hm, hcnt⟩
  refine ⟨⟨fun j hj => ?_, fun p hp => ?_⟩, by rw [hcnt, if_pos rfl]⟩
  · rw [hm j, A.none_past j hj]; split <;> rfl
  · rw [hcnt p]
    split
    · rename_i h; subst h
      unfold cnt
      rw [eq_comm, List.length_eq_zero_iff, List.filter_eq_nil_iff]
      intro j _
      rw [hm j]
      split
      · simpa using Ne.symm hp
      · simpa
    · rename_i h
      rw [A.count p hp]
      unfold cnt
      congr 1
      apply List.filter_congr
      intro j _
      rw [hm j]
      split
      · rename_i h'; simp [Ne.symm hp, h', Ne.symm h]
      · rfl

/-- **The bound.** If `room` admits a pid under `limit` and the index is
    free, the charge leaves its live objects at most `limit`. -/
theorem make_bounded (q : capabilities.core.quota.Quota) (pid limit : Std.U32) (i : Std.Usize)
    (N : Nat) (A : Acc q N) (hN : i.val < N) (hfree : makerL q.maker.val i.val = U32.max)
    (hpid : pid.val ≠ U32.max) (hi : i.val + 1 ≤ Usize.max) (hp : pid.val + 1 ≤ Usize.max)
    (hroom : ofL q.count.val pid.val < limit.val) :
    q.charge pid i ⦃ q' => Acc q' N ∧ cnt (makerL q'.maker.val) N pid.val ≤ limit.val ⦄ := by
  have hl : limit.val ≤ U32.max := by scalar_tac
  apply WP.spec_mono (charge_acc q pid i N A hN hfree hi hp (by omega))
  rintro q' ⟨A', h⟩
  refine ⟨A', ?_⟩
  rw [← A'.count _ hpid, h]; omega

/-! ### Axiom profile -/

#print axioms NonosExtraction.CapCoreQuota.limit_for_spec
#print axioms NonosExtraction.CapCoreQuota.of_spec
#print axioms NonosExtraction.CapCoreQuota.room_spec
#print axioms NonosExtraction.CapCoreQuota.charge_spec
#print axioms NonosExtraction.CapCoreQuota.release_spec
#print axioms NonosExtraction.CapCoreQuota.forget_loop_spec
#print axioms NonosExtraction.CapCoreQuota.forget_spec
#print axioms NonosExtraction.CapCoreQuota.cnt_update
#print axioms NonosExtraction.CapCoreQuota.charge_acc
#print axioms NonosExtraction.CapCoreQuota.release_acc
#print axioms NonosExtraction.CapCoreQuota.forget_acc
#print axioms NonosExtraction.CapCoreQuota.make_bounded

end NonosExtraction.CapCoreQuota
