/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The two rules of the agent loop, on the extracted code of
userland/agent_graph/src/rules.rs, which the forge calls for every write a
coder makes and before every merge.

- A write the box allows is still refused when its path is a sealed test or
  lies inside one (`write_allowed_never_touches_a_sealed_path`).
- A change merges only when it was approved and every sealed test it binds
  passed: each one its task proves, and each one that passed before it
  (`merge_allowed_only_green_and_approved`). Nothing else takes part, a
  the test of the tester included.

- A task moves only as section 4 of task_graph.md lists
  (`may_move_is_the_listed_moves`); a final state never moves, a task merges
  only from review and builds only when ready.
- An attempt is a repeat exactly when a failed attempt made the same change
  from the same base (`repeats_spec`); the loop guard ends a task at its
  second (`loop_ended_iff`); a rewind puts back exactly the base of the attempt,
  for a cause shown (`rewind_allowed_puts_back_the_base`).

What these do not say: that the forge passes the right lists. It builds
`sealed` from the seal lines of the graph and `before`/`now` from the box test
outcomes; those steps are Rust the host tests in agent_forge_proofs cover.
-/

import NonosExtraction.AgentRules

open Aeneas Aeneas.Std Result
open nonos_x_agent_rules

set_option linter.hashCommand false

namespace NonosExtraction.AgentRules

/-! ### The forwarding functions add nothing -/

theorem the_may_merge_wrapper_is_its_function (p b n : Slice Bool) (a : Bool) :
    may_merge p b n a = rules.merge.may_merge p b n a := rfl

theorem the_write_allowed_wrapper_is_its_function (x : Bool) (p : Slice Std.U8)
    (s : Slice (alloc.vec.Vec Std.U8)) :
    write_allowed x p s = rules.write.write_allowed x p s := rfl

/-! ### The merge rule -/

/-- Every sealed test from the `from_`-th on that the change binds passed:
    `p` says which tests the task proves, `f` which passed before the change
    (the forge `before`), `n` which passed on it. -/
def boundFrom (p f n : Slice Bool) (from_ : Nat) : Prop :=
  ∀ j, from_ ≤ j → j < p.length →
    (p.val[j]? = some true ∨ f.val[j]? = some true) → n.val[j]? = some true

/-- The test at `j` is bound and did not pass. -/
def failsAt (p f n : Slice Bool) (j : Nat) : Prop :=
  (p.val[j]? = some true ∨ f.val[j]? = some true) ∧ n.val[j]? ≠ some true

theorem bound_green_loop_spec (p f n : Slice Bool) (i : Std.Usize)
    (hf : f.length = p.length) (hn : n.length = p.length) :
    rules.merge.bound_green_loop p f n i ⦃ r => r = true ↔ boundFrom p f n i.val ⦄ := by
  unfold rules.merge.bound_green_loop
  apply loop.spec_decr_nat
    (measure := fun (k : Std.Usize) => p.length + 1 - k.val)
    (inv := fun (k : Std.Usize) => i.val ≤ k.val ∧
      ∀ j, i.val ≤ j → j < k.val → ¬ failsAt p f n j)
  · intro k ⟨hik, hok⟩
    unfold rules.merge.bound_green_loop.body
    step*
    all_goals first
      | (refine ⟨by scalar_tac, fun j h1 h2 => ?_, by scalar_tac⟩
         by_cases hj : j = k.val
         · subst hj
           simp only [failsAt]
           rw [List.getElem?_eq_getElem (by scalar_tac), List.getElem?_eq_getElem (by scalar_tac),
             List.getElem?_eq_getElem (by scalar_tac)]
           simp_all
         · exact hok j h1 (by scalar_tac))
      | (simp only [Bool.false_eq_true, false_iff]
         intro h
         have := h k.val hik (by scalar_tac) (by
           rw [List.getElem?_eq_getElem (by scalar_tac), List.getElem?_eq_getElem (by scalar_tac)]
           simp_all)
         rw [List.getElem?_eq_getElem (by scalar_tac)] at this
         simp_all)
      | (simp only [true_iff]
         intro j h1 h2 hbind
         by_contra hne
         exact hok j h1 (by scalar_tac) ⟨hbind, hne⟩)
  · exact ⟨le_refl _, fun j h1 h2 => absurd h2 (by omega)⟩

/-- The bound tests are green exactly when the three lists have one length
    and every bound test passed. -/
theorem bound_green_spec (p f n : Slice Bool) :
    rules.merge.bound_green p f n ⦃ r => r = true ↔
      (f.length = p.length ∧ n.length = p.length ∧ boundFrom p f n 0) ⦄ := by
  unfold rules.merge.bound_green
  dsimp only
  split
  · simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_and]
    intro h; scalar_tac
  · split
    · simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_and]
      intro _ h; scalar_tac
    · have hf : f.length = p.length := by scalar_tac
      have hn : n.length = p.length := by scalar_tac
      have := bound_green_loop_spec p f n 0#usize hf hn
      simpa [hf, hn] using this

/-- What a merge needs, in full: the rule says yes exactly when the change
    was approved, the lists describe the same sealed tests, and every sealed
    test the task proves and every one that passed before the change passed
    on it. -/
theorem may_merge_spec (p f n : Slice Bool) (a : Bool) :
    rules.merge.may_merge p f n a ⦃ r => r = true ↔
      (a = true ∧ f.length = p.length ∧ n.length = p.length ∧ boundFrom p f n 0) ⦄ := by
  unfold rules.merge.may_merge
  by_cases ha : a = true
  · simpa [ha] using bound_green_spec p f n
  · simp [ha]

/-- Theorem (b): a merge the rule allows was approved, every sealed test it
    must prove passed, and no sealed test that passed before failed. -/
theorem merge_allowed_only_green_and_approved (p f n : Slice Bool) (a : Bool)
    (h : may_merge p f n a = ok true) :
    a = true ∧ ∀ j, j < p.length →
      (p.val[j]? = some true → n.val[j]? = some true) ∧
      (f.val[j]? = some true → n.val[j]? = some true) := by
  have hs := may_merge_spec p f n a
  rw [the_may_merge_wrapper_is_its_function, h] at *
  simp only [WP.spec_ok, true_iff] at hs
  obtain ⟨ha, -, -, hb⟩ := hs
  exact ⟨ha, fun j hj => ⟨fun hp => hb j (Nat.zero_le _) hj (Or.inl hp),
    fun hf => hb j (Nat.zero_le _) hj (Or.inr hf)⟩⟩

/-! ### The sealed-write rule -/

/-- `path` is `folder` or lies inside it: `folder` bytes begin `path`,
    which either ends there or goes on with a `/`. -/
def touches (path folder : List Std.U8) : Prop :=
  folder.length ≤ path.length ∧ (∀ j, j < folder.length → path[j]? = folder[j]?) ∧
    (path.length = folder.length ∨ path[folder.length]? = some 47#u8)

theorem under_loop_spec (path folder : Slice Std.U8) (i : Std.Usize)
    (hle : folder.length ≤ path.length) (hi : i.val ≤ folder.length)
    (hpre : ∀ j, j < i.val → path.val[j]? = folder.val[j]?) :
    rules.write.under_loop path folder i ⦃ r => r = true ↔ touches path.val folder.val ⦄ := by
  unfold rules.write.under_loop
  apply loop.spec_decr_nat
    (measure := fun (k : Std.Usize) => folder.length + 1 - k.val)
    (inv := fun (k : Std.Usize) => k.val ≤ folder.length ∧
      ∀ j, j < k.val → path.val[j]? = folder.val[j]?)
  · intro k ⟨hk, hagree⟩
    unfold rules.write.under_loop.body
    step*
    · simp only [Bool.false_eq_true, false_iff, touches, not_and]
      intro _ hag
      have h := hag k.val (by scalar_tac)
      rw [List.getElem?_eq_getElem (by scalar_tac), List.getElem?_eq_getElem (by scalar_tac)] at h
      simp_all
    · refine ⟨by scalar_tac, fun j hj => ?_, by scalar_tac⟩
      by_cases hjk : j = k.val
      · subst hjk
        rw [List.getElem?_eq_getElem (by scalar_tac), List.getElem?_eq_getElem (by scalar_tac)]
        simp_all
        exact UScalar.eq_of_val_eq ‹_›
      · exact hagree j (by scalar_tac)
    · simp only [true_iff, touches]
      exact ⟨hle, fun j hj => hagree j (by scalar_tac), Or.inl (by scalar_tac)⟩
    · have hlen : folder.len.val = folder.val.length := by simp
      simp only [touches, decide_eq_true_eq]
      constructor
      · intro h
        refine ⟨hle, fun j hj => hagree j (by scalar_tac), Or.inr ?_⟩
        rw [List.getElem?_eq_getElem (by scalar_tac)]
        simp only [hlen] at i5_post
        rw [← i5_post, h]
      · rintro ⟨-, -, h | h⟩
        · exfalso; scalar_tac
        · rw [List.getElem?_eq_getElem (by scalar_tac)] at h
          simp only [hlen] at i5_post
          rw [i5_post]
          exact Option.some.inj h
  · exact ⟨hi, hpre⟩

/-- `under` answers exactly whether the path is the folder or inside it. -/
theorem under_spec (path folder : Slice Std.U8) :
    rules.write.under path folder ⦃ r => r = true ↔ touches path.val folder.val ⦄ := by
  unfold rules.write.under
  dsimp only
  split
  · simp only [WP.spec_ok, Bool.false_eq_true, false_iff, touches, not_and]
    intro h; scalar_tac
  · exact under_loop_spec path folder 0#usize (by scalar_tac) (by simp)
      (fun j hj => absurd hj (by simp))

@[local step]
private theorem under_step (path folder : Slice Std.U8) :
    rules.write.under path folder ⦃ r => r = true ↔ touches path.val folder.val ⦄ :=
  under_spec path folder

/-- One of the sealed paths, from the `from_`-th on, is the path or holds it. -/
def touchesFrom (path : Slice Std.U8) (sealed : Slice (alloc.vec.Vec Std.U8)) (from_ : Nat) :
    Prop :=
  ∃ j, from_ ≤ j ∧ ∃ v, sealed.val[j]? = some v ∧ touches path.val v.val

theorem under_any_loop_spec (path : Slice Std.U8) (sealed : Slice (alloc.vec.Vec Std.U8))
    (i : Std.Usize) :
    rules.write.under_any_loop path sealed i ⦃ r => r = true ↔ touchesFrom path sealed i.val ⦄ := by
  unfold rules.write.under_any_loop
  apply loop.spec_decr_nat
    (measure := fun (k : Std.Usize) => sealed.length + 1 - k.val)
    (inv := fun (k : Std.Usize) => i.val ≤ k.val ∧
      ∀ j, i.val ≤ j → j < k.val → ∀ v, sealed.val[j]? = some v → ¬ touches path.val v.val)
  · intro k ⟨hik, hnone⟩
    unfold rules.write.under_any_loop.body
    step*
    · have hd : (v.deref.val : List Std.U8) = v.val := rfl
      simp only [true_iff, touchesFrom]
      refine ⟨k.val, hik, v, ?_, ?_⟩
      · rw [v_post, List.getElem?_eq_getElem (by scalar_tac)]
      · rw [← hd]; exact b_post.mp ‹_›
    · refine ⟨by scalar_tac, fun j h1 h2 w hw => ?_, by scalar_tac⟩
      by_cases hj : j = k.val
      · subst hj
        rw [List.getElem?_eq_getElem (by scalar_tac)] at hw
        have hwv : w = v := by rw [v_post]; exact (Option.some.inj hw).symm
        subst hwv
        intro ht
        have hd : (w.deref.val : List Std.U8) = w.val := rfl
        exact ‹¬b = true› (b_post.mpr (by rw [hd]; exact ht))
      · exact hnone j h1 (by scalar_tac) w hw
    · simp only [Bool.false_eq_true, false_iff, touchesFrom, not_exists, not_and]
      intro j h1 w hw ht
      have hj : j < k.val := by
        obtain ⟨hlt, -⟩ := List.getElem?_eq_some_iff.mp hw
        scalar_tac
      exact hnone j h1 hj w hw ht
  · exact ⟨le_refl _, fun j h1 h2 => absurd h2 (by omega)⟩

/-- Theorem (a): a write the rule allows touches no sealed path. Whatever the
    box allowed, a path that is a sealed test or lies inside one is refused. -/
theorem write_allowed_never_touches_a_sealed_path (box : Bool) (path : Slice Std.U8)
    (sealed : Slice (alloc.vec.Vec Std.U8)) (h : write_allowed box path sealed = ok true) :
    box = true ∧ ∀ v ∈ sealed.val, ¬ touches path.val v.val := by
  rw [the_write_allowed_wrapper_is_its_function] at h
  unfold rules.write.write_allowed at h
  by_cases hb : box = true
  · subst hb
    simp only [ite_true] at h
    have hs := under_any_loop_spec path sealed 0#usize
    unfold rules.write.under_any at h
    obtain ⟨r, hr, hiff⟩ := WP.spec_imp_exists hs
    rw [hr] at h
    simp only [bind_tc_ok, ok.injEq] at h
    refine ⟨rfl, fun v hv ht => ?_⟩
    obtain ⟨j, hj⟩ := List.mem_iff_getElem?.mp hv
    have : r = true := hiff.mpr ⟨j, Nat.zero_le _, v, hj, ht⟩
    simp_all
  · simp [hb] at h

/-! ### The folders a task is given -/

/-- No sealed path from the `from_`-th on is the folder, holds it or lies in it. -/
def clearFrom (folder : Slice Std.U8) (sealed : Slice (alloc.vec.Vec Std.U8)) (from_ : Nat) :
    Prop :=
  ∀ j, from_ ≤ j → ∀ v, sealed.val[j]? = some v →
    ¬ touches v.val folder.val ∧ ¬ touches folder.val v.val

theorem folder_clear_loop_spec (folder : Slice Std.U8) (sealed : Slice (alloc.vec.Vec Std.U8))
    (i : Std.Usize) :
    rules.write.folder_clear_loop folder sealed i ⦃ r => r = true ↔ clearFrom folder sealed i.val ⦄ := by
  unfold rules.write.folder_clear_loop
  apply loop.spec_decr_nat
    (measure := fun (k : Std.Usize) => sealed.length + 1 - k.val)
    (inv := fun (k : Std.Usize) => i.val ≤ k.val ∧
      ∀ j, i.val ≤ j → j < k.val → ∀ v, sealed.val[j]? = some v →
        ¬ touches v.val folder.val ∧ ¬ touches folder.val v.val)
  · intro k ⟨hik, hok⟩
    unfold rules.write.folder_clear_loop.body
    step*
    · have hd : (v.deref.val : List Std.U8) = v.val := rfl
      simp only [Bool.false_eq_true, false_iff, clearFrom, not_forall]
      refine ⟨k.val, hik, v, ?_, ?_⟩
      · rw [v_post, List.getElem?_eq_getElem (by scalar_tac)]
      · intro h; exact h.1 (by rw [← hd]; exact b_post.mp ‹_›)
    · have hd : (v.deref.val : List Std.U8) = v.val := rfl
      simp only [Bool.false_eq_true, false_iff, clearFrom, not_forall]
      refine ⟨k.val, hik, v, ?_, ?_⟩
      · rw [v_post, List.getElem?_eq_getElem (by scalar_tac)]
      · intro h; exact h.2 (by rw [← hd]; exact b1_post.mp ‹_›)
    · refine ⟨by scalar_tac, fun j h1 h2 w hw => ?_, by scalar_tac⟩
      by_cases hj : j = k.val
      · subst hj
        rw [List.getElem?_eq_getElem (by scalar_tac)] at hw
        have hwv : w = v := by rw [v_post]; exact (Option.some.inj hw).symm
        subst hwv
        have hd : (w.deref.val : List Std.U8) = w.val := rfl
        refine ⟨fun ht => ‹¬b = true› (b_post.mpr (by rw [hd]; exact ht)),
          fun ht => ‹¬b1 = true› (b1_post.mpr (by rw [hd]; exact ht))⟩
      · exact hok j h1 (by scalar_tac) w hw
    · simp only [true_iff, clearFrom]
      intro j h1 w hw
      have hj : j < k.val := by
        obtain ⟨hlt, -⟩ := List.getElem?_eq_some_iff.mp hw
        scalar_tac
      exact hok j h1 hj w hw
  · exact ⟨le_refl _, fun j h1 h2 => absurd h2 (by omega)⟩

/-- No folder the graph reader lets a task write is a sealed test, holds one
    or lies inside one: so no write the box allows reaches a sealed test,
    and `write_allowed` refuses one regardless. -/
theorem folder_clear_spec (folder : Slice Std.U8) (sealed : Slice (alloc.vec.Vec Std.U8)) :
    folder_clear folder sealed ⦃ r => r = true ↔
      ∀ v ∈ sealed.val, ¬ touches v.val folder.val ∧ ¬ touches folder.val v.val ⦄ := by
  have := folder_clear_loop_spec folder sealed 0#usize
  unfold folder_clear rules.write.folder_clear
  refine WP.spec_mono this ?_
  intro r hr
  rw [hr]
  constructor
  · intro h v hv
    obtain ⟨j, hj⟩ := List.mem_iff_getElem?.mp hv
    exact h j (Nat.zero_le _) v hj
  · intro h j _ v hv
    exact h v (List.mem_of_getElem? hv)

/-! ### The task state machine (task_graph.md section 4) -/

open state in
/-- The moves section 4 lists, and only those. -/
def listedMove : State → State → Bool
  | .Pending, .Ready | .Pending, .Blocked => true
  | .Ready, .Building => true
  | .Building, .Testing | .Building, .Rewound | .Building, .Exhausted => true
  | .Testing, .Reviewing | .Testing, .Rewound | .Testing, .Exhausted => true
  | .Reviewing, .Merged | .Reviewing, .Rewound | .Reviewing, .Exhausted => true
  | .Rewound, .Ready | .Rewound, .Exhausted => true
  | _, _ => false

/-- The extracted rule allows exactly the moves the ABI lists. -/
theorem may_move_is_the_listed_moves (s t : state.State) :
    may_move s t = ok (listedMove s t) := by
  cases s <;> cases t <;> rfl

/-- A merged, exhausted or blocked task never moves again. -/
theorem a_final_state_never_moves (s t : state.State) (h : is_final s = ok true) :
    may_move s t = ok false := by
  cases s <;> cases t <;> simp_all [is_final, state.State.is_final, may_move, state.State.may_move]

/-- A task merges only from review: no attempt skips the sealed tests and
    the reviewer, and nothing merges twice. -/
theorem merged_only_from_reviewing (s : state.State) (h : may_move s .Merged = ok true) :
    s = .Reviewing := by
  cases s <;> simp_all [may_move, state.State.may_move]

/-- An attempt starts only from a task that is ready. -/
theorem building_only_from_ready (s : state.State) (h : may_move s .Building = ok true) :
    s = .Ready := by
  cases s <;> simp_all [may_move, state.State.may_move]

/-! ### The loop guard and the rewind -/

theorem same_loop_spec (a b : Array Std.U8 32#usize) (i : Std.Usize) (hi : i.val ≤ 32)
    (hpre : ∀ j, j < i.val → a.val[j]? = b.val[j]?) :
    rules.guard.same_loop a b i ⦃ r => r = true ↔ a = b ⦄ := by
  unfold rules.guard.same_loop
  apply loop.spec_decr_nat
    (measure := fun (k : Std.Usize) => 33 - k.val)
    (inv := fun (k : Std.Usize) => k.val ≤ 32 ∧ ∀ j, j < k.val → a.val[j]? = b.val[j]?)
  · intro k ⟨hk, hagree⟩
    unfold rules.guard.same_loop.body
    step*
    · refine ⟨by scalar_tac, fun j hj => ?_, by scalar_tac⟩
      by_cases hjk : j = k.val
      · subst hjk
        rw [List.getElem?_eq_getElem (by scalar_tac), List.getElem?_eq_getElem (by scalar_tac)]
        simp_all
        exact UScalar.eq_of_val_eq ‹_›
      · exact hagree j (by scalar_tac)
    · simp only [true_iff]
      apply Subtype.ext
      apply List.ext_getElem?
      intro j
      by_cases hj : j < 32
      · exact hagree j (by scalar_tac)
      · have ha : a.val.length = 32 := by simp
        have hb : b.val.length = 32 := by simp
        rw [List.getElem?_eq_none (by omega), List.getElem?_eq_none (by omega)]
  · exact ⟨hi, hpre⟩

/-- Two hashes are the same exactly when they are equal. -/
theorem same_spec (a b : Array Std.U8 32#usize) :
    rules.guard.same a b ⦃ r => r = true ↔ a = b ⦄ :=
  same_loop_spec a b 0#usize (by simp) (fun j hj => absurd hj (by simp))

@[local step]
private theorem same_step (a b : Array Std.U8 32#usize) :
    rules.guard.same a b ⦃ r => r = true ↔ a = b ⦄ :=
  same_spec a b

/-- Some failed attempt, from the `from_`-th on, made `diff` from `base`. -/
def failedWith (bases diffs : Slice (Array Std.U8 32#usize)) (base diff : Array Std.U8 32#usize)
    (from_ : Nat) : Prop :=
  ∃ k, from_ ≤ k ∧ bases.val[k]? = some base ∧ diffs.val[k]? = some diff

theorem repeats_loop_spec (bases diffs : Slice (Array Std.U8 32#usize))
    (base diff : Array Std.U8 32#usize) (i : Std.Usize) :
    rules.guard.repeats_loop bases diffs base diff i ⦃ r =>
      r = true ↔ failedWith bases diffs base diff i.val ⦄ := by
  unfold rules.guard.repeats_loop
  apply loop.spec_decr_nat
    (measure := fun (k : Std.Usize) => bases.length + 1 - k.val)
    (inv := fun (k : Std.Usize) => i.val ≤ k.val ∧
      ∀ j, i.val ≤ j → j < k.val → ¬ (bases.val[j]? = some base ∧ diffs.val[j]? = some diff))
  · intro k ⟨hik, hnone⟩
    unfold rules.guard.repeats_loop.body
    step*
    · simp only [true_iff, failedWith]
      refine ⟨k.val, hik, ?_, ?_⟩
      · rw [List.getElem?_eq_getElem (by scalar_tac)]; simp_all
      · rw [List.getElem?_eq_getElem (by scalar_tac)]; simp_all
    all_goals first
      | (refine ⟨by scalar_tac, fun j h1 h2 => ?_, by scalar_tac⟩
         by_cases hj : j = k.val
         · subst hj
           rw [List.getElem?_eq_getElem (by scalar_tac), List.getElem?_eq_getElem (by scalar_tac)]
           simp_all
         · exact hnone j h1 (by scalar_tac))
      | (simp only [Bool.false_eq_true, false_iff, failedWith, not_exists, not_and]
         intro j h1 hb hd
         have hj : j < k.val := by
           obtain ⟨hlt, -⟩ := List.getElem?_eq_some_iff.mp hb
           obtain ⟨hlt2, -⟩ := List.getElem?_eq_some_iff.mp hd
           scalar_tac
         exact hnone j h1 hj ⟨hb, hd⟩)
  · exact ⟨le_refl _, fun j h1 h2 => absurd h2 (by omega)⟩

/-- An attempt is a repeat exactly when some failed attempt made the same
    change from the same base. -/
theorem repeats_spec (bases diffs : Slice (Array Std.U8 32#usize))
    (base diff : Array Std.U8 32#usize) :
    repeats bases diffs base diff ⦃ r => r = true ↔ failedWith bases diffs base diff 0 ⦄ :=
  repeats_loop_spec bases diffs base diff 0#usize

/-- The loop guard ends a task exactly at its second repeat. -/
theorem loop_ended_iff (r : Std.U8) : loop_ended r = ok (decide (2 ≤ r.val)) := by
  simp only [loop_ended, rules.guard.loop_ended, rules.guard.LOOP_LIMIT]
  rfl

/-- A rewind the rule allows names a cause the run shows and puts back
    exactly the base of the attempt. -/
theorem rewind_allowed_puts_back_the_base (base tree : Array Std.U8 32#usize) (c : Bool)
    (h : rewind_allowed base tree c = ok true) : c = true ∧ tree = base := by
  simp only [rewind_allowed, rules.guard.rewind_allowed] at h
  by_cases hc : c = true
  · subst hc
    have hs := same_spec base tree
    simp only [ite_true] at h
    rw [h] at hs
    simp only [WP.spec_ok, true_iff] at hs
    exact ⟨rfl, hs.symm⟩
  · simp [hc] at h

/-! ### Axiom profile -/

#print axioms NonosExtraction.AgentRules.write_allowed_never_touches_a_sealed_path
#print axioms NonosExtraction.AgentRules.merge_allowed_only_green_and_approved
#print axioms NonosExtraction.AgentRules.may_merge_spec
#print axioms NonosExtraction.AgentRules.under_spec
#print axioms NonosExtraction.AgentRules.may_move_is_the_listed_moves
#print axioms NonosExtraction.AgentRules.a_final_state_never_moves
#print axioms NonosExtraction.AgentRules.merged_only_from_reviewing
#print axioms NonosExtraction.AgentRules.building_only_from_ready
#print axioms NonosExtraction.AgentRules.folder_clear_spec
#print axioms NonosExtraction.AgentRules.repeats_spec
#print axioms NonosExtraction.AgentRules.loop_ended_iff
#print axioms NonosExtraction.AgentRules.rewind_allowed_puts_back_the_base

end NonosExtraction.AgentRules
