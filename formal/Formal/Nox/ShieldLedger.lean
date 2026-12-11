/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The ledger of the shielded pool (`Shield.lean`): per asset, what the pool holds
equals the value of unspent notes, plus payouts credited but not claimed,
plus for ETH the gas reserve, plus `burned`. A ghost flag per leaf records
whether it is spent (`Synced` ties the flags to the nullifier list), and
`burned` grows only when the key destroys of a note it: a dummy input naming
the unspent note of the holder, or a note inserted at a position its key had
already spent a nullifier for.
-/

import Formal.Nox.Shield

namespace Formal.Nox.Shield

open Classical

/-- Unspent value of asset `x` over leaves with their spent flags. -/
def sumU (x : Asset) : List (Note × Bool) → Int
  | [] => 0
  | (n, f) :: l => (if n.a = x ∧ f = false then (n.v : Int) else 0) + sumU x l

/-- Spent value of asset `x`. -/
def sumS (x : Asset) : List (Note × Bool) → Int
  | [] => 0
  | (n, f) :: l => (if n.a = x ∧ f = true then (n.v : Int) else 0) + sumS x l

theorem sumU_sumS (x : Asset) : ∀ (l : List Note) (fl : List Bool), fl.length = l.length →
    sumU x (l.zip fl) + sumS x (l.zip fl) = valOf x l
  | [], [], _ => by simp [sumU, sumS, valOf]
  | [], _ :: _, h => by simp at h
  | _ :: _, [], h => by simp at h
  | n :: l, f :: fl, h => by
    simp only [List.zip_cons_cons, sumU, sumS, valOf_cons]
    have := sumU_sumS x l fl (by simpa using h)
    simp only [List.zip] at this
    cases f <;> by_cases hx : n.a = x <;> simp [hx] <;> omega

theorem sumU_app (x : Asset) : ∀ (A B : List (Note × Bool)), sumU x (A ++ B) = sumU x A + sumU x B
  | [], B => by simp [sumU]
  | (n, f) :: A, B => by
    have ih := sumU_app x A B
    show (if n.a = x ∧ f = false then (n.v : Int) else 0) + sumU x (A ++ B) = _
    rw [ih]; simp only [sumU]; omega

theorem sumU_append (x : Asset) (l m : List Note) (fl gm : List Bool) (h : fl.length = l.length) :
    sumU x ((l ++ m).zip (fl ++ gm)) = sumU x (l.zip fl) + sumU x (m.zip gm) := by
  rw [List.zip_append (by omega), sumU_app]

theorem sumU_set (x : Asset) : ∀ (l : List Note) (fl : List Bool) (p : Nat) (n : Note),
    l[p]? = some n → fl[p]? = some false →
    sumU x (l.zip (fl.set p true)) = sumU x (l.zip fl) - (if n.a = x then (n.v : Int) else 0)
  | [], _, _, _, h, _ => by simp at h
  | _ :: _, [], _, _, _, h => by simp at h
  | m :: l, f :: fl, 0, n, h1, h2 => by
    simp at h1 h2; subst h1; subst h2
    simp only [List.set_cons_zero, List.zip_cons_cons, sumU]
    by_cases hx : m.a = x <;> simp [hx] <;> omega
  | m :: l, f :: fl, p + 1, n, h1, h2 => by
    simp only [List.getElem?_cons_succ] at h1 h2
    have ih := sumU_set x l fl p n h1 h2
    simp only [List.set_cons_succ, List.zip_cons_cons, sumU]
    simp only [List.zip] at ih ⊢
    rw [ih]; omega

/-- The ghost part of the state: a spent flag per leaf, and the burned value. -/
structure G where
  flags : List Bool
  burned : Asset → Int

/-- The flags are the nullifier list verdicts, leaf by leaf. -/
def Synced (H : Hashes) (s : St) (g : G) : Prop :=
  g.flags.length = s.leaves.length ∧
    ∀ p n, s.leaves[p]? = some n → (g.flags[p]? = some true ↔ SpentAt H s.spent p n)

/-- The credited value of asset `x`. -/
def creditOf (x : Asset) : List (Addr × Asset × Nat) → Int
  | [] => 0
  | (_, a, v) :: cs => (if a = x then (v : Int) else 0) + creditOf x cs

/-- **The ledger.** -/
def Ledger (s : St) (g : G) : Prop :=
  ∀ x, s.held x = sumU x (s.leaves.zip g.flags) + creditOf x s.credits +
    (if x = ETH then s.reserve else 0) + g.burned x

/-- Input `i` names an unspent leaf its key owns. -/
def Match (H : Hashes) (leaves : List Note) (fl : List Bool) (i : Input) : Prop :=
  leaves[i.pos]? = some i.note ∧ H.tag i.nk = i.note.pk ∧ fl[i.pos]? = some false

/-- The ghost effect of one input: its leaf is flagged spent, and when the
    input is a dummy the value of the leaf is burned. -/
noncomputable def mark (H : Hashes) (leaves : List Note) (i : Input) (g : G) : G :=
  if Match H leaves g.flags i then
    { flags := g.flags.set i.pos true
      burned := if i.dummy then upd g.burned i.note.a i.note.v else g.burned }
  else g

/-- The flags of newly inserted leaves, from the nullifier list. -/
noncomputable def newFlags (H : Hashes) (spent : List Nat) (L : Nat) : List Note → List Bool
  | [] => []
  | n :: ns => decide (SpentAt H spent L n) :: newFlags H spent (L + 1) ns

theorem newFlags_length (H : Hashes) (spent : List Nat) :
    ∀ (L : Nat) (ns : List Note), (newFlags H spent L ns).length = ns.length
  | _, [] => rfl
  | L, n :: ns => by simp [newFlags, newFlags_length H spent (L + 1) ns]

theorem newFlags_get (H : Hashes) (spent : List Nat) :
    ∀ (L : Nat) (ns : List Note) (j : Nat) (n : Note), ns[j]? = some n →
      (newFlags H spent L ns)[j]? = some (decide (SpentAt H spent (L + j) n))
  | _, [], _, _, h => by simp at h
  | L, m :: ns, 0, n, h => by simp at h; subst h; simp [newFlags]
  | L, m :: ns, j + 1, n, h => by
    simp only [List.getElem?_cons_succ] at h
    simp only [newFlags, List.getElem?_cons_succ]
    rw [newFlags_get H spent (L + 1) ns j n h]
    congr 3; omega

theorem mark_length (H : Hashes) (leaves : List Note) (i : Input) (g : G) :
    (mark H leaves i g).flags.length = g.flags.length := by
  unfold mark; split <;> simp

theorem mark_get (H : Hashes) (leaves : List Note) (i : Input) (g : G) (q : Nat) :
    (mark H leaves i g).flags[q]? =
      if q = i.pos ∧ Match H leaves g.flags i then some true else g.flags[q]? := by
  unfold mark
  by_cases hm : Match H leaves g.flags i
  · rw [if_pos hm]
    have hlt : i.pos < g.flags.length := by
      obtain ⟨_, _, hf⟩ := hm
      exact (List.getElem?_eq_some_iff.mp hf).1
    by_cases hq : q = i.pos
    · subst hq
      simp [hm, List.getElem?_set_self hlt]
    · simp [hq, List.getElem?_set_ne (Ne.symm hq)]
  · rw [if_neg hm, if_neg (fun h => hm h.2)]

theorem mark_sum (H : Hashes) (leaves : List Note) (i : Input) (g : G) (x : Asset) :
    sumU x (leaves.zip (mark H leaves i g).flags) =
      sumU x (leaves.zip g.flags) -
        (if Match H leaves g.flags i ∧ i.note.a = x then (i.note.v : Int) else 0) := by
  unfold mark
  by_cases hm : Match H leaves g.flags i
  · rw [if_pos hm]
    simp only
    rw [sumU_set x leaves g.flags i.pos i.note hm.1 hm.2.2]
    by_cases hx : i.note.a = x <;> simp [hx, hm]
  · rw [if_neg hm]; simp [hm]

theorem mark_burned (H : Hashes) (leaves : List Note) (i : Input) (g : G) (x : Asset) :
    (mark H leaves i g).burned x = g.burned x +
      (if Match H leaves g.flags i ∧ i.dummy = true ∧ i.note.a = x then (i.note.v : Int) else 0) := by
  unfold mark
  by_cases hm : Match H leaves g.flags i
  · rw [if_pos hm]
    cases hd : i.dummy
    · simp [hd]
    · simp only [if_true, upd]
      by_cases hx : x = i.note.a
      · subst hx; simp [hm]
      · simp [hx, Ne.symm hx]
  · rw [if_neg hm]; simp [hm]

/-- Input the nullifier of `i` is that of leaf `p` holding `n` under a key owning it. -/
def Hit (H : Hashes) (i : Input) (p : Nat) (n : Note) : Prop :=
  p = i.pos ∧ n = i.note ∧ H.tag i.nk = n.pk

theorem hit_iff (H : Hashes) (I : Injective H) (i : Input) (p : Nat) (n : Note) :
    (∃ nk, H.tag nk = n.pk ∧ H.nf nk (H.cm n) p = H.nf i.nk (H.cm i.note) i.pos) ↔ Hit H i p n := by
  constructor
  · rintro ⟨nk, ht, he⟩
    obtain ⟨hk, hc, hp⟩ := I.nf _ _ _ _ _ _ he
    subst hk
    exact ⟨hp, I.cm _ _ hc, ht⟩
  · rintro ⟨hp, hn, ht⟩
    subst hp; subst hn
    exact ⟨i.nk, ht, rfl⟩

theorem spentAt_cons2 (H : Hashes) (I : Injective H) (sp : List Nat) (i0 i1 : Input) (p : Nat)
    (n : Note) :
    SpentAt H (H.nf i0.nk (H.cm i0.note) i0.pos :: H.nf i1.nk (H.cm i1.note) i1.pos :: sp) p n ↔
      SpentAt H sp p n ∨ Hit H i0 p n ∨ Hit H i1 p n := by
  rw [← hit_iff H I i0, ← hit_iff H I i1]
  constructor
  · rintro ⟨nk, ht, hm⟩
    simp only [List.mem_cons] at hm
    rcases hm with e | e | e
    · exact Or.inr (Or.inl ⟨nk, ht, e⟩)
    · exact Or.inr (Or.inr ⟨nk, ht, e⟩)
    · exact Or.inl ⟨nk, ht, e⟩
  · rintro (⟨nk, ht, hm⟩ | ⟨nk, ht, e⟩ | ⟨nk, ht, e⟩)
    · exact ⟨nk, ht, by simp [hm]⟩
    · exact ⟨nk, ht, by simp [e]⟩
    · exact ⟨nk, ht, by simp [e]⟩

/-- The two inputs of an admitted record never hit one leaf. -/
theorem hits_differ (H : Hashes) (i0 i1 : Input) (p : Nat) (n : Note)
    (hne : H.nf i0.nk (H.cm i0.note) i0.pos ≠ H.nf i1.nk (H.cm i1.note) i1.pos)
    (I : Injective H) (h0 : Hit H i0 p n) (h1 : Hit H i1 p n) : False := by
  obtain ⟨p0, n0, t0⟩ := h0
  obtain ⟨p1, n1, t1⟩ := h1
  have hk : i0.nk = i1.nk := I.tag _ _ (by rw [t0, t1])
  apply hne; rw [← p0, ← p1, ← n0, ← n1, hk]

theorem flag_some (fl : List Bool) (leaves : List Note) (hl : fl.length = leaves.length) (p : Nat)
    (n : Note) (h : leaves[p]? = some n) : fl[p]? = some true ∨ fl[p]? = some false := by
  have hp : p < fl.length := by rw [hl]; exact (List.getElem?_eq_some_iff.mp h).1
  rw [List.getElem?_eq_getElem hp]
  cases fl[p] <;> simp

/-- After both inputs' marks, an old leaf is flagged exactly when it was, or
    one input hit it. -/
theorem marks_get (H : Hashes) (leaves : List Note) (g : G) (i0 i1 : Input) (p : Nat) (n : Note)
    (hl : g.flags.length = leaves.length) (hp : leaves[p]? = some n) :
    (mark H leaves i1 (mark H leaves i0 g)).flags[p]? = some true ↔
      g.flags[p]? = some true ∨ Hit H i0 p n ∨ Hit H i1 p n := by
  have hl0 : (mark H leaves i0 g).flags.length = leaves.length := by rw [mark_length]; exact hl
  rw [mark_get, mark_get]
  constructor
  · intro h
    split at h
    · rename_i hc
      obtain ⟨rfl, hpos, ht, _⟩ := hc
      rw [hpos] at hp; cases hp
      exact Or.inr (Or.inr ⟨rfl, rfl, ht⟩)
    · split at h
      · rename_i _ hc
        obtain ⟨rfl, hpos, ht, _⟩ := hc
        rw [hpos] at hp; cases hp
        exact Or.inr (Or.inl ⟨rfl, rfl, ht⟩)
      · exact Or.inl h
  · intro h
    by_cases c1 : p = i1.pos ∧ Match H leaves (mark H leaves i0 g).flags i1
    · rw [if_pos c1]
    · rw [if_neg c1]
      by_cases c0 : p = i0.pos ∧ Match H leaves g.flags i0
      · rw [if_pos c0]
      · rw [if_neg c0]
        rcases h with h | ⟨hp0, hn0, ht0⟩ | ⟨hp1, hn1, ht1⟩
        · exact h
        · rcases flag_some g.flags leaves hl p n hp with hf | hf
          · exact hf
          · exact absurd ⟨hp0, hp0 ▸ hn0 ▸ hp, hn0 ▸ ht0, hp0 ▸ hf⟩ c0
        · have := flag_some (mark H leaves i0 g).flags leaves hl0 p n hp
          rcases this with hf | hf
          · rw [mark_get] at hf
            split at hf
            · rename_i hc; exact absurd hc c0
            · exact hf
          · exact absurd ⟨hp1, hp1 ▸ hn1 ▸ hp, hn1 ▸ ht1, hp1 ▸ hf⟩ c1

/-- The ghost effect of executing a record with its witness. -/
noncomputable def gexec (H : Hashes) (s : St) (i0 i1 : Input) (r : Record) (g : G) : G :=
  let g1 := mark H s.leaves i1 (mark H s.leaves i0 g)
  let new := r.outs ++ [zeroNote]
  let nf := newFlags H (r.nf0 :: r.nf1 :: s.spent) s.leaves.length new
  { flags := g1.flags ++ nf, burned := fun x => g1.burned x + sumS x (new.zip nf) }

/-- What a path sends out in ETH for a record fee and tip. -/
def ethOut (path : Path) (pt : Bool) (r : Record) : Int :=
  match path with
  | .settle => (r.fee : Int) + r.tip
  | .account => if pt then (r.tip : Int) else 0

/-- What a path adds to the gas reserve. -/
def toReserve (path : Path) (r : Record) : Int :=
  match path with
  | .settle => 0
  | .account => r.fee

/-- What a path credits in ETH for a refused tip. -/
def tipCredit (path : Path) (pt : Bool) (r : Record) : Int :=
  match path with
  | .settle => 0
  | .account => if pt then 0 else r.tip

theorem exec_eq {path : Path} {po pt : Bool} {payee : Addr} {s s' : St} {r : Record}
    (h : exec path po pt payee s r = some s') :
    Admit path s r ∧ s'.leaves = s.leaves ++ (r.outs ++ [zeroNote]) ∧
      s'.spent = r.nf0 :: r.nf1 :: s.spent ∧ s'.reserve = s.reserve + toReserve path r ∧
      (∀ x, s'.held x = s.held x + (if x = r.asset then (r.amountIn : Int) else 0) -
        (if x = ETH then ethOut path pt r else 0) -
        (if po = true ∧ x = r.asset then (r.amountOut : Int) else 0)) ∧
      (∀ x, creditOf x s'.credits = creditOf x s.credits +
        (if x = ETH then tipCredit path pt r else 0) +
        (if po = false ∧ x = r.asset then (r.amountOut : Int) else 0)) := by
  unfold exec at h
  split at h
  · rename_i ha
    cases h
    refine ⟨ha, by simp, rfl, ?_, fun x => ?_, fun x => ?_⟩
    · cases path <;> simp [toReserve]
    · cases path <;> cases po <;> cases pt <;>
        by_cases h1 : x = r.asset <;> by_cases h2 : x = ETH <;>
        simp [upd, ethOut, h1, h2, eq_comm (a := r.asset)] <;> (repeat' split) <;> omega
    · cases path <;> cases po <;> cases pt <;>
        by_cases h1 : x = r.asset <;> by_cases h2 : x = ETH <;>
        simp [creditOf, tipCredit, h1, h2, eq_comm (a := r.asset)] <;> (repeat' split) <;>
        first | omega | (exfalso; apply h2; apply Eq.symm; assumption)
  · cases h

/-- **Executing a record keeps the flags in step with the nullifier list.** -/
theorem exec_synced (H : Hashes) (I : Injective H) (path : Path) (po pt : Bool) (payee : Addr)
    (s s' : St) (g : G) (i0 i1 : Input) (r : Record) (hR : Rel H s.leaves i0 i1 r)
    (hS : Synced H s g) (h : exec path po pt payee s r = some s') :
    Synced H s' (gexec H s i0 i1 r g) := by
  obtain ⟨_, hlv, hsp, _, _, _⟩ := exec_eq h
  have hl1 : (mark H s.leaves i1 (mark H s.leaves i0 g)).flags.length = s.leaves.length := by
    rw [mark_length, mark_length]; exact hS.1
  refine ⟨?_, fun p n hp => ?_⟩
  · simp only [gexec, List.length_append, newFlags_length, hlv, hl1]
  · rw [hlv] at hp
    rw [hsp, hR.nf0, hR.nf1]
    simp only [gexec]
    by_cases hpl : p < s.leaves.length
    · rw [List.getElem?_append_left hpl] at hp
      rw [List.getElem?_append_left (by rw [hl1]; exact hpl), spentAt_cons2 H I,
        marks_get H s.leaves g i0 i1 p n hS.1 hp, hS.2 p n hp]
    · have hpl' : s.leaves.length ≤ p := by omega
      rw [List.getElem?_append_right hpl'] at hp
      rw [List.getElem?_append_right (by rw [hl1]; exact hpl'), hl1,
        ← hR.nf0, ← hR.nf1, newFlags_get H _ _ _ _ _ hp]
      have : s.leaves.length + (p - s.leaves.length) = p := by omega
      rw [this]
      simp

theorem real_match (H : Hashes) (I : Injective H) (s : St) (g : G) (i : Input) (hS : Synced H s g)
    (hleaf : s.leaves[i.pos]? = some i.note) (hown : H.tag i.nk = i.note.pk)
    (hnf : H.nf i.nk (H.cm i.note) i.pos ∉ s.spent) : Match H s.leaves g.flags i := by
  refine ⟨hleaf, hown, ?_⟩
  rcases flag_some g.flags s.leaves hS.1 i.pos i.note hleaf with hf | hf
  · exact absurd ((hS.2 _ _ hleaf).mp hf) (real_unspent H I _ i hown hnf)
  · exact hf

/-- The second input matches the same after the mark of the first one, unless
    both hit one leaf, which an admitted record rules out. -/
theorem match_after (H : Hashes) (I : Injective H) (leaves : List Note) (g : G) (i0 i1 : Input)
    (hne : H.nf i0.nk (H.cm i0.note) i0.pos ≠ H.nf i1.nk (H.cm i1.note) i1.pos)
    (h : Match H leaves g.flags i1) : Match H leaves (mark H leaves i0 g).flags i1 := by
  refine ⟨h.1, h.2.1, ?_⟩
  rw [mark_get]
  split
  · rename_i hc
    obtain ⟨hp, hl0, ht0, _⟩ := hc
    have h1 := h.1
    rw [hp, hl0] at h1
    have hn : i0.note = i1.note := Option.some.inj h1
    exact (hits_differ H i0 i1 i1.pos i1.note hne I ⟨hp, hn.symm, hn ▸ ht0⟩
      ⟨rfl, rfl, h.2.1⟩).elim
  · exact h.2.2

theorem valOf_append (x : Asset) (l m : List Note) : valOf x (l ++ m) = valOf x l + valOf x m := by
  induction l with
  | nil => simp [valOf]
  | cons n l ih => rw [List.cons_append, valOf_cons, valOf_cons, ih]; omega

theorem valOf_reals_eq (x : Asset) (i0 i1 : Input) :
    valOf x (reals i0 i1) =
      (if i0.dummy = false ∧ i0.note.a = x then (i0.note.v : Int) else 0) +
      (if i1.dummy = false ∧ i1.note.a = x then (i1.note.v : Int) else 0) := by
  unfold reals
  cases h0 : i0.dummy <;> cases h1 : i1.dummy <;> simp [valOf_cons, valOf]

/-- What one input takes from unspent value, less what it burns: its value
    when it is real, nothing when it is a dummy. -/
theorem take_minus_burn (M : Prop) (i : Input) (x : Asset) (hreal : i.dummy = false → M) :
    ((if M ∧ i.note.a = x then (i.note.v : Int) else 0) -
      (if M ∧ i.dummy = true ∧ i.note.a = x then (i.note.v : Int) else 0)) =
      (if i.dummy = false ∧ i.note.a = x then (i.note.v : Int) else 0) := by
  cases hd : i.dummy
  · have hm := hreal hd
    by_cases hx : i.note.a = x <;> simp [hm, hx]
  · by_cases hm : M <;> by_cases hx : i.note.a = x <;> simp [hm, hx]

theorem creditOf_cons (x : Asset) (c : Addr) (a : Asset) (v : Nat) (cs : List (Addr × Asset × Nat)) :
    creditOf x ((c, a, v) :: cs) = (if a = x then (v : Int) else 0) + creditOf x cs := rfl

/-- **Executing a record keeps the ledger.** -/
theorem exec_ledger (H : Hashes) (I : Injective H) (path : Path) (po pt : Bool) (payee : Addr) (s s' : St) (g : G)
    (i0 i1 : Input) (r : Record) (hR : Rel H s.leaves i0 i1 r) (hS : Synced H s g)
    (hL : Ledger s g) (h : exec path po pt payee s r = some s') : Ledger s' (gexec H s i0 i1 r g) := by
  obtain ⟨ha, hlv, hsp, hres, hheld, hcred⟩ := exec_eq h
  have hne : H.nf i0.nk (H.cm i0.note) i0.pos ≠ H.nf i1.nk (H.cm i1.note) i1.pos := by
    rw [← hR.nf0, ← hR.nf1]; exact ha.1
  have m0 : i0.dummy = false → Match H s.leaves g.flags i0 := fun hd =>
    real_match H I s g i0 hS (hR.real0 hd).1 (hR.real0 hd).2 (hR.nf0 ▸ ha.2.1)
  have m1 : i1.dummy = false → Match H s.leaves (mark H s.leaves i0 g).flags i1 := fun hd =>
    match_after H I s.leaves g i0 i1 hne
      (real_match H I s g i1 hS (hR.real1 hd).1 (hR.real1 hd).2 (hR.nf1 ▸ ha.2.2.1))
  have hl1 : (mark H s.leaves i1 (mark H s.leaves i0 g)).flags.length = s.leaves.length := by
    rw [mark_length, mark_length]; exact hS.1
  intro x
  have hv := hR.value x
  rw [valOf_reals x i0 i1 hR.zero0 hR.zero1, valOf_reals_eq] at hv
  have k0 := take_minus_burn (Match H s.leaves g.flags i0) i0 x m0
  have k1 := take_minus_burn (Match H s.leaves (mark H s.leaves i0 g).flags i1) i1 x m1
  have hN := sumU_sumS x (r.outs ++ [zeroNote])
    (newFlags H (r.nf0 :: r.nf1 :: s.spent) s.leaves.length (r.outs ++ [zeroNote]))
    (newFlags_length _ _ _ _)
  rw [valOf_append] at hN
  have hz : valOf x [zeroNote] = 0 := by simp [valOf, zeroNote]
  have hLx := hL x
  simp only [gexec]
  rw [hlv, sumU_append x s.leaves _ _ _ hl1, mark_sum, mark_sum, mark_burned, mark_burned,
    hres, hheld x, hcred x]
  cases path <;> cases po <;> cases pt <;>
    by_cases ha1 : x = r.asset <;> by_cases ha2 : x = ETH <;>
    (first | have e1 := eq_false ha1 | have e1 := eq_true ha1) <;>
    (first | have e1' := eq_false (Ne.symm ha1) | have e1' := eq_true ha1.symm) <;>
    (first | have e2 := eq_false ha2 | have e2 := eq_true ha2) <;>
    simp only [ethOut, toReserve, tipCredit, e1, e1', e2, if_true, if_false, true_and, and_true,
      false_and, and_false, Bool.false_eq_true, Bool.true_eq_false] at hv hLx k0 k1 ⊢ <;> omega

/-- A recipient credited value of asset `x`. -/
def creditTo (c : Addr) (x : Asset) : List (Addr × Asset × Nat) → Int
  | [] => 0
  | (d, a, v) :: cs => (if d = c ∧ a = x then (v : Int) else 0) + creditTo c x cs

theorem creditOf_split (c : Addr) (x : Asset) : ∀ cs : List (Addr × Asset × Nat),
    creditOf x cs = creditOf x (cs.filter fun e => e.1 ≠ c) + creditTo c x cs
  | [] => by simp [creditOf, creditTo]
  | (d, a, v) :: cs => by
    have ih := creditOf_split c x cs
    simp only [ne_eq] at ih
    by_cases hd : d = c
    · subst hd
      simp only [creditOf_cons, creditTo, List.filter_cons, ne_eq, not_true_eq_false,
        decide_false, Bool.false_eq_true, if_false, true_and]
      rw [ih]; omega
    · simp only [creditOf_cons, creditTo, List.filter_cons, ne_eq, hd, not_false_eq_true,
        decide_true, if_true, false_and, if_false, creditOf_cons]
      rw [ih]; omega

theorem creditOf_nonneg (x : Asset) : ∀ cs : List (Addr × Asset × Nat), 0 ≤ creditOf x cs
  | [] => by simp [creditOf]
  | (_, a, v) :: cs => by
    rw [creditOf_cons]; have := creditOf_nonneg x cs; split <;> omega

theorem sumU_nonneg (x : Asset) : ∀ l : List (Note × Bool), 0 ≤ sumU x l
  | [] => by simp [sumU]
  | (n, f) :: l => by simp only [sumU]; have := sumU_nonneg x l; split <;> omega

theorem sumS_nonneg (x : Asset) : ∀ l : List (Note × Bool), 0 ≤ sumS x l
  | [] => by simp [sumS]
  | (n, f) :: l => by simp only [sumS]; have := sumS_nonneg x l; split <;> omega

/-- The calls of the pool. A batch is its records executed in order, each with a
    witness; the batch fails as a whole if one record fails. -/
inductive Op where
  /-- One record by `settle` or by the ERC-4337 `execute`; `po` and `pt` say
      whether the payout and the tip were accepted rather than credited. -/
  | exec (path : Path) (po pt : Bool) (payee : Addr) (r : Record) (i0 i1 : Input)
  /-- A recipient takes its credited payouts. -/
  | claim (c : Addr)
  /-- Validation pays the EntryPoint what it is missing, from the reserve. -/
  | prefund (g : Nat)
  /-- The deployer seed or an EntryPoint refund returns to the reserve. -/
  | refund (g : Nat)

/-- One call. An executed record must carry a witness satisfying the
    relation: that is what the soundness of the proof gives. -/
noncomputable def step (H : Hashes) (sg : St × G) : Op → Option (St × G)
  | .exec path po pt payee r i0 i1 =>
    if Rel H sg.1.leaves i0 i1 r then
      (exec path po pt payee sg.1 r).map fun s' => (s', gexec H sg.1 i0 i1 r sg.2)
    else none
  | .claim c =>
    some ({ sg.1 with held := fun x => sg.1.held x - creditTo c x sg.1.credits,
                      credits := sg.1.credits.filter fun e => e.1 ≠ c }, sg.2)
  | .prefund g =>
    if (g : Int) ≤ sg.1.reserve then
      some ({ sg.1 with reserve := sg.1.reserve - g, held := upd sg.1.held ETH (-(g : Int)) }, sg.2)
    else none
  | .refund g =>
    some ({ sg.1 with reserve := sg.1.reserve + g, held := upd sg.1.held ETH (g : Int) }, sg.2)

noncomputable def run (H : Hashes) (sg : St × G) : List Op → Option (St × G)
  | [] => some sg
  | op :: ops => (step H sg op).bind fun sg' => run H sg' ops

/-- The pool at deployment, holding nothing. -/
def init : St × G := (⟨[], [], fun _ => 0, 0, []⟩, ⟨[], fun _ => 0⟩)

/-- Everything the pool keeps true. -/
structure Good (H : Hashes) (sg : St × G) : Prop where
  synced : Synced H sg.1 sg.2
  ledger : Ledger sg.1 sg.2
  nodup : sg.1.spent.Nodup
  reserve : 0 ≤ sg.1.reserve
  burned : ∀ x, 0 ≤ sg.2.burned x

theorem step_good (H : Hashes) (I : Injective H) (sg sg' : St × G) (op : Op) (G0 : Good H sg)
    (h : step H sg op = some sg') : Good H sg' := by
  obtain ⟨s, g⟩ := sg
  have u : ∀ (f : Asset → Int) (a : Asset) (d : Int) (y : Asset),
      upd f a d y = f y + (if y = a then d else 0) := fun f a d y => by unfold upd; split <;> simp
  cases op with
  | exec path po pt payee r i0 i1 =>
    simp only [step] at h
    split at h
    · rename_i hR
      cases he : exec path po pt payee s r with
      | none => rw [he] at h; cases h
      | some s' =>
        rw [he] at h; cases h
        refine ⟨exec_synced H I path po pt payee s s' g i0 i1 r hR G0.synced he,
          exec_ledger H I path po pt payee s s' g i0 i1 r hR G0.synced G0.ledger he,
          exec_nodup he G0.nodup, ?_, fun x => ?_⟩
        · rw [(exec_eq he).2.2.2.1]; have := G0.reserve; simp only at this
          cases path <;> simp [toReserve] <;> omega
        · simp only [gexec]
          rw [mark_burned, mark_burned]
          have hb := G0.burned x
          simp only at hb
          have := sumS_nonneg x ((r.outs ++ [zeroNote]).zip
            (newFlags H (r.nf0 :: r.nf1 :: s.spent) s.leaves.length (r.outs ++ [zeroNote])))
          split <;> split <;> omega
    · cases h
  | claim c =>
    simp only [step] at h; cases h
    refine ⟨G0.synced, fun x => ?_, G0.nodup, G0.reserve, G0.burned⟩
    have := G0.ledger x
    simp only at this ⊢
    rw [creditOf_split c x s.credits] at this
    simp only [ne_eq] at this ⊢
    omega
  | prefund g =>
    simp only [step] at h
    split at h
    · rename_i hg; cases h
      refine ⟨G0.synced, fun x => ?_, G0.nodup, by simp only at hg ⊢; omega, G0.burned⟩
      have := G0.ledger x
      simp only [u]
      by_cases hx : x = ETH <;> simp only [hx, if_true, if_false] at this ⊢ <;> omega
    · cases h
  | refund g =>
    simp only [step] at h; cases h
    refine ⟨G0.synced, fun x => ?_, G0.nodup, by have := G0.reserve; simp only at this ⊢; omega,
      G0.burned⟩
    have := G0.ledger x
    simp only [u]
    by_cases hx : x = ETH <;> simp only [hx, if_true, if_false] at this ⊢ <;> omega

theorem init_good (H : Hashes) : Good H init :=
  ⟨⟨rfl, fun p n h => by simp [init] at h⟩, fun x => by simp [init, sumU, creditOf],
    List.nodup_nil, Int.le_refl _, fun _ => Int.le_refl _⟩

/-- **The pool ledger over every run from deployment.** Per asset, what the
    pool holds equals the unspent notes, plus credited payouts, plus (for
    ETH) the gas reserve, plus value burned by its own key; no nullifier is
    accepted twice; and what it holds never goes below zero. -/
theorem pool_ledger (H : Hashes) (I : Injective H) (ops : List Op) (s : St) (g : G)
    (h : run H init ops = some (s, g)) :
    Ledger s g ∧ Synced H s g ∧ s.spent.Nodup ∧ ∀ x, 0 ≤ s.held x := by
  have key : ∀ (ops : List Op) (sg sg' : St × G), Good H sg → run H sg ops = some sg' → Good H sg' := by
    intro ops
    induction ops with
    | nil => intro sg sg' G0 h; simp [run] at h; subst h; exact G0
    | cons op ops ih =>
      intro sg sg' G0 h
      simp only [run] at h
      cases hs : step H sg op with
      | none => rw [hs] at h; cases h
      | some sg1 => rw [hs] at h; exact ih sg1 sg' (step_good H I sg sg1 op G0 hs) h
  have G1 := key ops init (s, g) (init_good H) h
  refine ⟨G1.ledger, G1.synced, G1.nodup, fun x => ?_⟩
  have hl := G1.ledger x
  have h1 := sumU_nonneg x (s.leaves.zip g.flags)
  have h2 := creditOf_nonneg x s.credits
  have h3 := G1.reserve
  have h4 := G1.burned x
  simp only at hl h3 h4
  split at hl <;> omega


end Formal.Nox.Shield
