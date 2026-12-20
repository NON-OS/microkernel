/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The capability core on n cores (F-8, F-M4). Every call into the core
(src/capabilities/held.rs: `run`, `open_process`, `join_thread`,
`leave_process`, `set_class_mask`) takes the one spin lock `HELD`, works on
the state behind it and lets go; Rust lets no code reach that state without
the guard. Here n cores interleave in any order: a core takes the lock by a
compare and swap from free to held (a failed swap changes nothing and is
left out), carries out its call as any number of steps on the shared state,
one at a time, while the other cores go on taking theirs, and frees the
lock. Each step is atomic and every core sees the steps in one order, the
order the locked swap and the release store of the lock give on x86.

Proven, over every interleaving that starts with the lock free:
- `one_inside`: at most one core holds the lock;
- `serial`: while the lock is free, the shared state is what one core gets
  carrying out the finished calls one after another, in the order they took
  the lock; `serial_inside` gives the state part way through a call;
- `can_step`: some core can always take a step, so the lock alone never
  stops every core.

Not proven: that every waiting core is let in. The spin lock is not fair,
and a core can lose the swap for ever.
-/

namespace Formal.Cores

inductive Pc where
  | wait
  | inside
  | out
  deriving DecidableEq

structure Core (Op : Type) where
  pc : Pc
  op : Op
  done : Nat

structure Sys (σ Op : Type) (n : Nat) where
  held : Bool
  mem : σ
  cores : Fin n → Core Op
  finished : List Op

variable {σ Op : Type} {n : Nat}

def upd {α : Type} (f : Fin n → α) (i : Fin n) (a : α) : Fin n → α :=
  fun j => if j = i then a else f j

theorem upd_same {α : Type} (f : Fin n → α) (i : Fin n) (a : α) : upd f i a i = a := by
  simp [upd]

theorem upd_other {α : Type} (f : Fin n → α) (i j : Fin n) (a : α) (h : j ≠ i) :
    upd f i a j = f j := by
  simp [upd, h]

/-- The steps on the shared state that carry out one call. -/
def apply (s : σ) (fs : List (σ → σ)) : σ := fs.foldl (fun m f => f m) s

/-- One core carrying out the calls one after another. -/
def serialRun (work : Op → List (σ → σ)) (s : σ) (ops : List Op) : σ :=
  ops.foldl (fun m o => apply m (work o)) s

inductive Step (work : Op → List (σ → σ)) : Sys σ Op n → Sys σ Op n → Prop where
  | take (s : Sys σ Op n) (i : Fin n) (hw : (s.cores i).pc = .wait) (hf : s.held = false) :
      Step work s { s with held := true,
                           cores := upd s.cores i { s.cores i with pc := .inside, done := 0 } }
  | work (s : Sys σ Op n) (i : Fin n) (hi : (s.cores i).pc = .inside)
      (hd : (s.cores i).done < (work (s.cores i).op).length) :
      Step work s { s with mem := (work (s.cores i).op)[(s.cores i).done] s.mem,
                           cores := upd s.cores i { s.cores i with done := (s.cores i).done + 1 } }
  | free (s : Sys σ Op n) (i : Fin n) (hi : (s.cores i).pc = .inside)
      (hd : (s.cores i).done = (work (s.cores i).op).length) :
      Step work s { s with held := false, finished := s.finished ++ [(s.cores i).op],
                           cores := upd s.cores i { s.cores i with pc := .out } }
  | call (s : Sys σ Op n) (i : Fin n) (o : Op) (ho : (s.cores i).pc = .out) :
      Step work s { s with cores := upd s.cores i { s.cores i with pc := .wait, op := o } }

inductive Reach (work : Op → List (σ → σ)) (s0 : Sys σ Op n) : Sys σ Op n → Prop where
  | start : Reach work s0 s0
  | step {s t} : Reach work s0 s → Step work s t → Reach work s0 t

/-- A start: the lock free, no core inside, nothing finished. -/
def Start (s0 : Sys σ Op n) : Prop :=
  s0.held = false ∧ s0.finished = [] ∧ ∀ i, (s0.cores i).pc ≠ .inside

def Inv (work : Op → List (σ → σ)) (m0 : σ) (s : Sys σ Op n) : Prop :=
  (∀ i j, (s.cores i).pc = .inside → (s.cores j).pc = .inside → i = j) ∧
  (s.held = true ↔ ∃ i, (s.cores i).pc = .inside) ∧
  (∀ i, (s.cores i).pc = .inside →
      (s.cores i).done ≤ (work (s.cores i).op).length ∧
      s.mem = apply (serialRun work m0 s.finished) ((work (s.cores i).op).take (s.cores i).done)) ∧
  (s.held = false → s.mem = serialRun work m0 s.finished)

theorem apply_take_succ (s : σ) (fs : List (σ → σ)) (d : Nat) (h : d < fs.length) :
    apply s (fs.take (d + 1)) = fs[d] (apply s (fs.take d)) := by
  unfold apply
  rw [List.take_succ, List.foldl_append, List.getElem?_eq_getElem h]
  rfl

theorem serialRun_snoc (work : Op → List (σ → σ)) (s : σ) (ops : List Op) (o : Op) :
    serialRun work s (ops ++ [o]) = apply (serialRun work s ops) (work o) := by
  unfold serialRun; rw [List.foldl_append]; rfl

theorem inv_start (work : Op → List (σ → σ)) (s0 : Sys σ Op n) (h : Start s0) :
    Inv work s0.mem s0 := by
  obtain ⟨hf, hn, hi⟩ := h
  refine ⟨fun i _ hi' _ => absurd hi' (hi i), ?_, fun i hi' => absurd hi' (hi i), ?_⟩
  · rw [hf]; simp only [Bool.false_eq_true, false_iff, not_exists]; exact hi
  · intro _; rw [hn]; rfl

theorem inv_step (work : Op → List (σ → σ)) (m0 : σ) {s t : Sys σ Op n}
    (hs : Inv work m0 s) (st : Step work s t) : Inv work m0 t := by
  obtain ⟨h1, h2, h3, h4⟩ := hs
  cases st with
  | take i hw hf =>
    have none : ∀ j, (s.cores j).pc ≠ .inside := by
      intro j hj; have := h2.mpr ⟨j, hj⟩; rw [hf] at this; cases this
    have only : ∀ j, (upd s.cores i { s.cores i with pc := .inside, done := 0 } j).pc = .inside →
        j = i := by
      intro j hj
      by_cases e : j = i
      · exact e
      · simp only [upd_other _ _ _ _ e] at hj; exact absurd hj (none j)
    refine ⟨fun a b ha hb => (only a ha).trans (only b hb).symm, ?_, ?_, ?_⟩
    · exact ⟨fun _ => ⟨i, by simp only [upd_same]⟩, fun _ => rfl⟩
    · intro j hj
      have e := only j hj; subst e
      simp only [upd_same]
      exact ⟨Nat.zero_le _, by rw [h4 hf]; rfl⟩
    · intro h; cases h
  | work i hi hd =>
    have same : ∀ j, (upd s.cores i { s.cores i with done := (s.cores i).done + 1 } j).pc =
        (s.cores j).pc := by
      intro j; by_cases e : j = i
      · subst e; simp only [upd_same]
      · simp only [upd_other _ _ _ _ e]
    refine ⟨fun a b ha hb => h1 a b ((same a) ▸ ha) ((same b) ▸ hb), ?_, ?_, ?_⟩
    · simp only [same]; exact h2
    · intro j hj
      rw [same] at hj
      have e := h1 j i hj hi; subst e
      simp only [upd_same]
      refine ⟨hd, ?_⟩
      rw [apply_take_succ _ _ _ hd, ← (h3 j hi).2]
    · intro hf; rw [h2.mpr ⟨i, hi⟩] at hf; cases hf
  | free i hi hd =>
    have only : ∀ j, (upd s.cores i { s.cores i with pc := .out } j).pc = .inside → False := by
      intro j hj
      by_cases e : j = i
      · subst e; simp only [upd_same] at hj; cases hj
      · simp only [upd_other _ _ _ _ e] at hj
        exact e (h1 j i hj hi)
    refine ⟨fun a _ ha _ => (only a ha).elim, ?_, fun j hj => (only j hj).elim, ?_⟩
    · simp only [Bool.false_eq_true, false_iff, not_exists]; exact only
    · intro _
      simp only
      rw [serialRun_snoc, (h3 i hi).2, hd, List.take_length]
  | call i o ho =>
    have same : ∀ j, (upd s.cores i { s.cores i with pc := .wait, op := o } j).pc = .inside →
        (s.cores j).pc = .inside ∧ j ≠ i := by
      intro j hj
      by_cases e : j = i
      · subst e; simp only [upd_same] at hj; cases hj
      · simp only [upd_other _ _ _ _ e] at hj; exact ⟨hj, e⟩
    refine ⟨fun a b ha hb => h1 a b (same a ha).1 (same b hb).1, ?_, ?_, h4⟩
    · constructor
      · intro hh
        obtain ⟨j, hj⟩ := h2.mp hh
        refine ⟨j, ?_⟩
        have : j ≠ i := by intro e; subst e; rw [ho] at hj; cases hj
        simp only [upd_other _ _ _ _ this]; exact hj
      · rintro ⟨j, hj⟩; exact h2.mpr ⟨j, (same j hj).1⟩
    · intro j hj
      obtain ⟨hj', ne⟩ := same j hj
      simp only [upd_other _ _ _ _ ne]
      exact h3 j hj'

theorem inv_reach (work : Op → List (σ → σ)) (s0 : Sys σ Op n) (h : Start s0)
    {s : Sys σ Op n} (r : Reach work s0 s) : Inv work s0.mem s := by
  induction r with
  | start => exact inv_start work s0 h
  | step _ st ih => exact inv_step work s0.mem ih st

/-- At most one core holds the lock. -/
theorem one_inside (work : Op → List (σ → σ)) (s0 : Sys σ Op n) (h : Start s0)
    {s : Sys σ Op n} (r : Reach work s0 s) (i j : Fin n)
    (hi : (s.cores i).pc = .inside) (hj : (s.cores j).pc = .inside) : i = j :=
  (inv_reach work s0 h r).1 i j hi hj

/-- While the lock is free, the shared state is the finished calls carried
    out one after another, in the order they took the lock. -/
theorem serial (work : Op → List (σ → σ)) (s0 : Sys σ Op n) (h : Start s0)
    {s : Sys σ Op n} (r : Reach work s0 s) (hf : s.held = false) :
    s.mem = serialRun work s0.mem s.finished :=
  (inv_reach work s0 h r).2.2.2 hf

/-- With a core inside, the shared state is the finished calls carried out
    one after another, then the steps that core has taken of its own. -/
theorem serial_inside (work : Op → List (σ → σ)) (s0 : Sys σ Op n) (h : Start s0)
    {s : Sys σ Op n} (r : Reach work s0 s) (i : Fin n) (hi : (s.cores i).pc = .inside) :
    s.mem = apply (serialRun work s0.mem s.finished) ((work (s.cores i).op).take (s.cores i).done) :=
  ((inv_reach work s0 h r).2.2.1 i hi).2

/-- Some core can always take a step. -/
theorem can_step [Inhabited Op] (work : Op → List (σ → σ)) (s0 : Sys σ Op n) (h : Start s0)
    {s : Sys σ Op n} (r : Reach work s0 s) (i : Fin n) : ∃ t, Step work s t := by
  have hs := inv_reach work s0 h r
  have inside_steps : ∀ j, (s.cores j).pc = .inside → ∃ t, Step work s t := by
    intro j hj
    rcases Nat.lt_or_eq_of_le (hs.2.2.1 j hj).1 with lt | eq
    · exact ⟨_, Step.work s j hj lt⟩
    · exact ⟨_, Step.free s j hj eq⟩
  match hp : (s.cores i).pc with
  | .out => exact ⟨_, Step.call s i default hp⟩
  | .inside => exact inside_steps i hp
  | .wait =>
    cases hh : s.held with
    | false => exact ⟨_, Step.take s i hp hh⟩
    | true =>
      obtain ⟨j, hj⟩ := hs.2.1.mp hh
      exact inside_steps j hj

end Formal.Cores
