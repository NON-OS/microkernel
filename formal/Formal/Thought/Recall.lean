/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The recall filter of Memory (F-15, M-3, a bounded slice):
src/thought/grant/recall.rs, `recall(g, labels)`: one label per record in
store order; the indices kept are the records whose label `g` covers, the
others are counted as refused. The query is not an input, so no wording of
it reaches a record of another label.

- recall_kept: a record is kept exactly when its label is covered, which is
  exactly when `check` allows a recall of that label;
- recall_count: kept and refused add up to the records;
- recall_incr: the kept indices are in store order, each once;
- recall_narrow: a narrowed thought keeps a subset of what each of the two
  grant sets keeps;
- recall_reach: over any chain of forks from a root, every record kept is
  one the root keeps;
- a_record_is_kept: the statements are not empty.

That the Rust is this model is proved in verification/extraction
(GrantRecallRefinement, GrantCheckRefinement, GrantNarrowRefinement).
Out of scope (the row stays partial): a kernel caller of `recall` (none on
main: userland/kernel_proofs runs it); the ranking after it; the store and
its encryption (M-1, M-4).
-/
import Formal.Thought.Grant

namespace Formal.Thought.Grant

/-- The loop of recall.rs, from index `i`. -/
def recallK (g : Grants) : List Nat → Nat → List Nat × Nat
  | [], _ => ([], 0)
  | l :: ls, i =>
    let r := recallK g ls (i + 1)
    if covers g l then (i :: r.1, r.2) else (r.1, r.2 + 1)

def recall (g : Grants) (labels : List Nat) : List Nat × Nat := recallK g labels 0

theorem recallK_kept (g : Grants) : ∀ (ls : List Nat) (i k : Nat),
    k ∈ (recallK g ls i).1 ↔ i ≤ k ∧ ∃ l, ls[k - i]? = some l ∧ covers g l = true
  | [], i, k => by simp [recallK]
  | l :: ls, i, k => by
    have ih := recallK_kept g ls (i + 1) k
    by_cases hc : covers g l = true
    · simp only [recallK, hc, if_true, List.mem_cons, ih]
      by_cases e : k = i
      · subst e; simp [hc]
      · constructor
        · rintro (rfl | ⟨h1, l', h2, h3⟩)
          · exact absurd rfl e
          · refine ⟨by omega, l', ?_, h3⟩
            rw [show k - i = (k - (i + 1)) + 1 by omega]
            simpa using h2
        · rintro ⟨h1, l', h2, h3⟩
          right
          refine ⟨by omega, l', ?_, h3⟩
          rw [show k - i = (k - (i + 1)) + 1 by omega] at h2
          simpa using h2
    · simp only [recallK, hc, List.mem_cons, ih]
      simp only [Bool.false_eq_true, if_false, ih]
      constructor
      · rintro ⟨h1, l', h2, h3⟩
        refine ⟨by omega, l', ?_, h3⟩
        rw [show k - i = (k - (i + 1)) + 1 by omega]
        simpa using h2
      · rintro ⟨h1, l', h2, h3⟩
        by_cases e : k = i
        · subst e
          simp at h2
          subst h2
          exact absurd h3 hc
        · refine ⟨by omega, l', ?_, h3⟩
          rw [show k - i = (k - (i + 1)) + 1 by omega] at h2
          simpa using h2

theorem recall_kept (g : Grants) (labels : List Nat) (k : Nat) :
    k ∈ (recall g labels).1 ↔ ∃ l, labels[k]? = some l ∧ check g (.recall l) = true := by
  simp [recall, recallK_kept, check]

theorem recallK_count (g : Grants) : ∀ (ls : List Nat) (i : Nat),
    (recallK g ls i).1.length + (recallK g ls i).2 = ls.length
  | [], _ => rfl
  | l :: ls, i => by
    have := recallK_count g ls (i + 1)
    by_cases hc : covers g l = true <;> simp [recallK, hc] <;> omega

theorem recall_count (g : Grants) (labels : List Nat) :
    (recall g labels).1.length + (recall g labels).2 = labels.length :=
  recallK_count g labels 0

theorem recallK_incr (g : Grants) : ∀ (ls : List Nat) (i : Nat), Incr (recallK g ls i).1
  | [], _ => trivial
  | l :: ls, i => by
    by_cases hc : covers g l = true
    · simp only [recallK, hc, if_true]
      exact incr_cons (fun z hz => by have := (recallK_kept g ls (i + 1) z).mp hz; omega)
        (recallK_incr g ls (i + 1))
    · simp only [recallK, hc, Bool.false_eq_true, if_false]
      exact recallK_incr g ls (i + 1)

theorem recall_incr (g : Grants) (labels : List Nat) : Incr (recall g labels).1 := recallK_incr g labels 0

theorem recall_narrow {p a : Grants} (hp : Incr p.labels) (ha : Incr a.labels) (labels : List Nat) (k : Nat)
    (h : k ∈ (recall (narrow p a) labels).1) : k ∈ (recall p labels).1 ∧ k ∈ (recall a labels).1 := by
  obtain ⟨l, hl, hc⟩ := (recall_kept _ _ k).mp h
  have := check_narrow hp ha _ hc
  exact ⟨(recall_kept _ _ k).mpr ⟨l, hl, this.1⟩, (recall_kept _ _ k).mpr ⟨l, hl, this.2⟩⟩

theorem recall_reach {root g : Grants} (hr : Incr root.labels) (h : Reach root g) (labels : List Nat) (k : Nat)
    (hk : k ∈ (recall g labels).1) : k ∈ (recall root labels).1 := by
  obtain ⟨l, hl, hc⟩ := (recall_kept _ _ k).mp hk
  exact (recall_kept _ _ k).mpr ⟨l, hl, reach_check hr h _ hc⟩

/-- Not empty: of three records under labels 5, 7 and 5, grants over label 5
keep the first and the third and refuse one. -/
theorem a_record_is_kept : recall ⟨[5], 0, false⟩ [5, 7, 5] = ([0, 2], 1) := by decide

end Formal.Thought.Grant
