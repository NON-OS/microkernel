/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The shielded pool v3, nox/vyper/src/NoxShieldPool.vy and its shield_*.vy
modules, as a state machine over notes. `exec` is one record of `settle`
(one transfer, one proof, one transaction) and `Op.claim` is `claim`; the
pool has no other call that moves value. Amounts are in the pool unit
(10^9 base units), as the records carry them; the contract multiplies by
the unit on both sides.

A note `(v, a, pk, rho)` sits in the tree at a position. The hashes are
parameters (`Hashes`): the commitment `cm`, the owner tag `tag nk` of a
spending key and the nullifier `nf nk cm pos`. A leaf is spent when its
nullifier, under a key whose tag is the owner of the note, is in the spent list
(`SpentAt`). The proof is not modelled: a record executes with a witness,
and the theorems assume the witness satisfies the transfer relation
(`Rel`), which is what the soundness of the STARK gives.
-/

namespace Formal.Nox.Shield

open Classical

abbrev Asset := Nat
abbrev Addr := Nat

/-- ETH is asset 0. -/
def ETH : Asset := 0

structure Note where
  v : Nat
  a : Asset
  pk : Nat
  rho : Nat
  deriving DecidableEq

/-- The zero leaf each transfer inserts after its three outputs. -/
def zeroNote : Note := ⟨0, 0, 0, 0⟩

/-- The hashes inside the proof. -/
structure Hashes where
  cm : Note → Nat
  tag : Nat → Nat
  nf : Nat → Nat → Nat → Nat
  /-- The nullifier of a dummy input, from its seed (`H_NF_DUMMY`, tag 3). -/
  nfD : Nat → Nat

/-- **The dummy tag.** the nullifier of a dummy is never a real one: the two
    hashes are domain-separated by their tags (2 for a real nullifier, 3 for
    those of a dummy). A hypothesis on `H`, named where a theorem uses it. -/
def DummyTag (H : Hashes) : Prop := ∀ s k c p, H.nfD s ≠ H.nf k c p

/-- The collision-freedom the theorems assume, as hypotheses. -/
structure Injective (H : Hashes) : Prop where
  cm : ∀ a b, H.cm a = H.cm b → a = b
  tag : ∀ a b, H.tag a = H.tag b → a = b
  nf : ∀ k c p k' c' p', H.nf k c p = H.nf k' c' p' → k = k' ∧ c = c' ∧ p = p'

/-- One input of a transfer, as the prover knows it. -/
structure Input where
  dummy : Bool
  pos : Nat
  nk : Nat
  note : Note
  /-- The nullifier seed of a dummy. -/
  seed : Nat

/-- The nullifier of an input: a real its from its key, note and position, a
    dummy from its seed. -/
def nfOf (H : Hashes) (i : Input) : Nat :=
  if i.dummy then H.nfD i.seed else H.nf i.nk (H.cm i.note) i.pos

theorem nfOf_real {H : Hashes} {i : Input} (h : i.dummy = false) :
    nfOf H i = H.nf i.nk (H.cm i.note) i.pos := by simp [nfOf, h]

/-- One transfer record, with its output notes (the chain sees their
    commitments). -/
structure Record where
  nf0 : Nat
  nf1 : Nat
  outs : List Note
  fee : Nat
  tip : Nat
  asset : Asset
  amountIn : Nat
  amountOut : Nat
  cp : Addr

/-- Leaf `p`, holding `n`, is spent under the nullifier list. -/
def SpentAt (H : Hashes) (spent : List Nat) (p : Nat) (n : Note) : Prop :=
  ∃ nk, H.tag nk = n.pk ∧ H.nf nk (H.cm n) p ∈ spent

/-- The value of asset `x` that a list of inputs or outputs carries. -/
def valOf (x : Asset) (ns : List Note) : Int :=
  (ns.map fun n => if n.a = x then (n.v : Int) else 0).foldr (· + ·) 0

/-- **The transfer relation**, as the AIR enforces it: each input
    nullifier is its own (a dummy from its seed); a real input is the note at its position in the
    tree, owned by its key; a dummy carries no value; and per asset, inputs
    and the deposit equal outputs, the withdrawal, and for ETH the fee and
    the tip. -/
structure Rel (H : Hashes) (leaves : List Note) (i0 i1 : Input) (r : Record) : Prop where
  nf0 : r.nf0 = nfOf H i0
  nf1 : r.nf1 = nfOf H i1
  real0 : i0.dummy = false → leaves[i0.pos]? = some i0.note ∧ H.tag i0.nk = i0.note.pk
  real1 : i1.dummy = false → leaves[i1.pos]? = some i1.note ∧ H.tag i1.nk = i1.note.pk
  zero0 : i0.dummy = true → i0.note.v = 0
  zero1 : i1.dummy = true → i1.note.v = 0
  value : ∀ x, valOf x [i0.note, i1.note] + (if x = r.asset then (r.amountIn : Int) else 0) =
    valOf x r.outs + (if x = r.asset then (r.amountOut : Int) else 0) +
      (if x = ETH then (r.fee : Int) + r.tip else 0)

/-- The state of the pool. `leaves` is the notes of the tree (ghost: the chain stores
    their commitments); `credits` are payouts a recipient refused, owed to it. -/
structure St where
  leaves : List Note
  spent : List Nat
  held : Asset → Int
  credits : List (Addr × Asset × Nat)

/-- `settle` checks on a record before it moves value: two different
    nullifiers, neither spent (`shield_spend.vy` `spend`), and value moving
    one way (`shield_record.vy` `one_way`). -/
def Admit (s : St) (r : Record) : Prop :=
  r.nf0 ≠ r.nf1 ∧ r.nf0 ∉ s.spent ∧ r.nf1 ∉ s.spent ∧ (r.amountIn = 0 ∨ r.amountOut = 0)

instance (s : St) (r : Record) : Decidable (Admit s r) := by
  unfold Admit; infer_instance

def upd (f : Asset → Int) (x : Asset) (d : Int) : Asset → Int :=
  fun y => if y = x then f y + d else f y

/-- One record settled: the nullifiers spent, the outputs and a zero leaf
    inserted, the deposit taken in, the fee and the tip sent to the payee,
    and the withdrawal paid to the counterparty or, when it refuses it,
    credited (`shield_payout.vy` `pay`). `paysOut` is whether it accepts. -/
def exec (paysOut : Bool) (s : St) (r : Record) : Option St :=
  if Admit s r then
    let held2 := upd (upd s.held r.asset r.amountIn) ETH (-((r.fee : Int) + r.tip))
    some { leaves := s.leaves ++ r.outs ++ [zeroNote]
           spent := r.nf0 :: r.nf1 :: s.spent
           held := if paysOut then upd held2 r.asset (-(r.amountOut : Int)) else held2
           credits := if paysOut then s.credits else (r.cp, r.asset, r.amountOut) :: s.credits }
  else none

/-- **Each nullifier is accepted once.** An executed record nullifiers
    were not spent before, and differ. -/
theorem exec_fresh {po : Bool} {s s' : St} {r : Record} (h : exec po s r = some s') :
    r.nf0 ∉ s.spent ∧ r.nf1 ∉ s.spent ∧ r.nf0 ≠ r.nf1 ∧ s'.spent = r.nf0 :: r.nf1 :: s.spent := by
  unfold exec at h
  split at h
  · rename_i ha; cases h; exact ⟨ha.2.1, ha.2.2.1, ha.1, rfl⟩
  · cases h

/-- The spent list never repeats a nullifier, over every run of executions. -/
theorem exec_nodup {po : Bool} {s s' : St} {r : Record} (h : exec po s r = some s')
    (hs : s.spent.Nodup) : s'.spent.Nodup := by
  obtain ⟨h0, h1, hne, he⟩ := exec_fresh h
  rw [he]
  exact List.nodup_cons.mpr ⟨by simp [hne, h0], List.nodup_cons.mpr ⟨h1, hs⟩⟩

/-- The real inputs' notes. -/
def reals (i0 i1 : Input) : List Note :=
  (if i0.dummy then [] else [i0.note]) ++ (if i1.dummy then [] else [i1.note])

theorem valOf_cons (x : Asset) (n : Note) (ns : List Note) :
    valOf x (n :: ns) = (if n.a = x then (n.v : Int) else 0) + valOf x ns := rfl

theorem valOf_nonneg (x : Asset) (ns : List Note) : 0 ≤ valOf x ns := by
  induction ns with
  | nil => simp [valOf]
  | cons n ns ih => rw [valOf_cons]; split <;> omega

theorem valOf_reals (x : Asset) (i0 i1 : Input) (z0 : i0.dummy = true → i0.note.v = 0)
    (z1 : i1.dummy = true → i1.note.v = 0) : valOf x [i0.note, i1.note] = valOf x (reals i0 i1) := by
  unfold reals
  cases h0 : i0.dummy <;> cases h1 : i1.dummy <;>
    simp [valOf_cons, valOf, h0, h1, z0, z1]

/-- A real input names an unspent leaf: its nullifier, not yet spent, is the
    only one that leaf can have. -/
theorem real_unspent (H : Hashes) (I : Injective H) (spent : List Nat) (i : Input)
    (hown : H.tag i.nk = i.note.pk) (hnf : H.nf i.nk (H.cm i.note) i.pos ∉ spent) :
    ¬ SpentAt H spent i.pos i.note := by
  rintro ⟨nk, ht, hin⟩
  have : nk = i.nk := I.tag _ _ (by rw [ht, hown])
  subst this; exact hnf hin

/-- **No payout without a proven note.** A record the pool executes, whose
    witness satisfies the relation, spends only unspent leaves of the tree,
    two different ones when both are real; and per asset, what it pays out
    (the withdrawal, and for ETH the fee and the tip) is at most the value
    of those notes plus its deposit. -/
theorem paid_from_notes (H : Hashes) (I : Injective H) (po : Bool)
    (s s' : St) (i0 i1 : Input) (r : Record) (hR : Rel H s.leaves i0 i1 r)
    (h : exec po s r = some s') :
    (i0.dummy = false → s.leaves[i0.pos]? = some i0.note ∧ ¬ SpentAt H s.spent i0.pos i0.note) ∧
    (i1.dummy = false → s.leaves[i1.pos]? = some i1.note ∧ ¬ SpentAt H s.spent i1.pos i1.note) ∧
    (i0.dummy = false → i1.dummy = false → i0.pos ≠ i1.pos) ∧
    (∀ x, (if x = r.asset then (r.amountOut : Int) else 0) + (if x = ETH then (r.fee : Int) + r.tip else 0) ≤
      valOf x (reals i0 i1) + (if x = r.asset then (r.amountIn : Int) else 0)) := by
  obtain ⟨h0, h1, hne, _⟩ := exec_fresh h
  refine ⟨fun hd => ⟨(hR.real0 hd).1, real_unspent H I _ i0 (hR.real0 hd).2
      (by rw [← nfOf_real hd, ← hR.nf0]; exact h0)⟩,
    fun hd => ⟨(hR.real1 hd).1, real_unspent H I _ i1 (hR.real1 hd).2
      (by rw [← nfOf_real hd, ← hR.nf1]; exact h1)⟩,
    fun hd0 hd1 hp => ?_, fun x => ?_⟩
  · have e0 := (hR.real0 hd0).1
    have e1 := (hR.real1 hd1).1
    rw [hp, e1] at e0
    have hn : i0.note = i1.note := (Option.some.inj e0).symm
    have hk : i0.nk = i1.nk := I.tag _ _ (by rw [(hR.real0 hd0).2, (hR.real1 hd1).2, hn])
    apply hne; rw [hR.nf0, hR.nf1, nfOf_real hd0, nfOf_real hd1, hk, hn, hp]
  · have hv := hR.value x
    rw [valOf_reals x i0 i1 hR.zero0 hR.zero1] at hv
    have := valOf_nonneg x r.outs
    omega

end Formal.Nox.Shield
