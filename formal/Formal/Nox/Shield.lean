/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The shielded pool, nox/vyper/src/NoxShieldPool.vy and its shield_*.vy
modules, as a state machine over notes. `exec` is one record of
`shield_direct.vy` (`settle`, the primary path, or `settle_batch`) or of the
ERC-4337 path `execute` (`Path`), `Op.claim` is `claim`,
`Op.prefund` is validation `draw`, `Op.refund` the reserve `seed` and
EntryPoint refunds. Amounts are in the unit of the pool (10^9 base units), as
the records carry them; the contract multiplies by the unit on both sides.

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
    nullifier is its own; a real input is the note at its position in the
    tree, owned by its key; a dummy carries no value; and per asset, inputs
    and the deposit equal outputs, the withdrawal, and for ETH the fee and
    the tip. -/
structure Rel (H : Hashes) (leaves : List Note) (i0 i1 : Input) (r : Record) : Prop where
  nf0 : r.nf0 = H.nf i0.nk (H.cm i0.note) i0.pos
  nf1 : r.nf1 = H.nf i1.nk (H.cm i1.note) i1.pos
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
  reserve : Int
  credits : List (Addr × Asset × Nat)

/-- The two ways a record reaches the pool (nox/vyper/src/NoxShieldPool.vy):
    `shield_direct.vy` `settle` or `settle_batch`, sent by any account,
    which takes deposits and sends the fee
    and the tip to the payee; and the ERC-4337 path (`shield_account.vy`,
    `validateUserOp` then `execute`), which takes no deposit, adds the fee
    to the gas reserve and pays the tip to the payee or credits it. -/
inductive Path where
  | settle
  | account
  deriving DecidableEq

/-- The checks of the contract on a record before it executes
    (the per-record check in `shield_batch.vy`, and `shield_spend.vy` `claim`): two different
    nullifiers, neither spent, value moving one way, and no deposit on the
    ERC-4337 path. -/
def Admit (path : Path) (s : St) (r : Record) : Prop :=
  r.nf0 ≠ r.nf1 ∧ r.nf0 ∉ s.spent ∧ r.nf1 ∉ s.spent ∧ (r.amountIn = 0 ∨ r.amountOut = 0) ∧
    (path = .account → r.amountIn = 0)

instance (path : Path) (s : St) (r : Record) : Decidable (Admit path s r) := by
  unfold Admit; infer_instance

def upd (f : Asset → Int) (x : Asset) (d : Int) : Asset → Int :=
  fun y => if y = x then f y + d else f y

/-- One record executed (`shield_batch.vy` `apply`): the nullifiers spent,
    the outputs and a zero leaf inserted, the deposit taken in, the fee and
    the tip handled as the path says, and the withdrawal paid or, when its
    recipient refuses it, credited (`shield_reserve.vy` `pay`). `paysOut`
    and `paysTip` are whether those recipients accept; `payee` takes tips. -/
def exec (path : Path) (paysOut paysTip : Bool) (payee : Addr) (s : St) (r : Record) : Option St :=
  if Admit path s r then
    let held1 := upd s.held r.asset r.amountIn
    let held2 := match path with
      | .settle => upd held1 ETH (-((r.fee : Int) + r.tip))
      | .account => if paysTip then upd held1 ETH (-(r.tip : Int)) else held1
    let cred2 := match path with
      | .settle => s.credits
      | .account => if paysTip then s.credits else (payee, ETH, r.tip) :: s.credits
    some { leaves := s.leaves ++ r.outs ++ [zeroNote]
           spent := r.nf0 :: r.nf1 :: s.spent
           held := if paysOut then upd held2 r.asset (-(r.amountOut : Int)) else held2
           reserve := match path with | .settle => s.reserve | .account => s.reserve + r.fee
           credits := if paysOut then cred2 else (r.cp, r.asset, r.amountOut) :: cred2 }
  else none

/-- **Each nullifier is accepted once.** An executed record nullifiers
    were not spent before, and differ. -/
theorem exec_fresh {path : Path} {po pt : Bool} {payee : Addr} {s s' : St} {r : Record}
    (h : exec path po pt payee s r = some s') :
    r.nf0 ∉ s.spent ∧ r.nf1 ∉ s.spent ∧ r.nf0 ≠ r.nf1 ∧ s'.spent = r.nf0 :: r.nf1 :: s.spent := by
  unfold exec at h
  split at h
  · rename_i ha; cases h; exact ⟨ha.2.1, ha.2.2.1, ha.1, rfl⟩
  · cases h

/-- The spent list never repeats a nullifier, over every run of executions. -/
theorem exec_nodup {path : Path} {po pt : Bool} {payee : Addr} {s s' : St} {r : Record}
    (h : exec path po pt payee s r = some s')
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
theorem paid_from_notes (H : Hashes) (I : Injective H) (path : Path) (po pt : Bool) (payee : Addr)
    (s s' : St) (i0 i1 : Input) (r : Record) (hR : Rel H s.leaves i0 i1 r)
    (h : exec path po pt payee s r = some s') :
    (i0.dummy = false → s.leaves[i0.pos]? = some i0.note ∧ ¬ SpentAt H s.spent i0.pos i0.note) ∧
    (i1.dummy = false → s.leaves[i1.pos]? = some i1.note ∧ ¬ SpentAt H s.spent i1.pos i1.note) ∧
    (i0.dummy = false → i1.dummy = false → i0.pos ≠ i1.pos) ∧
    (∀ x, (if x = r.asset then (r.amountOut : Int) else 0) + (if x = ETH then (r.fee : Int) + r.tip else 0) ≤
      valOf x (reals i0 i1) + (if x = r.asset then (r.amountIn : Int) else 0)) := by
  obtain ⟨h0, h1, hne, _⟩ := exec_fresh h
  refine ⟨fun hd => ⟨(hR.real0 hd).1, real_unspent H I _ i0 (hR.real0 hd).2 (hR.nf0 ▸ h0)⟩,
    fun hd => ⟨(hR.real1 hd).1, real_unspent H I _ i1 (hR.real1 hd).2 (hR.nf1 ▸ h1)⟩,
    fun hd0 hd1 hp => ?_, fun x => ?_⟩
  · have e0 := (hR.real0 hd0).1
    have e1 := (hR.real1 hd1).1
    rw [hp, e1] at e0
    have hn : i0.note = i1.note := (Option.some.inj e0).symm
    have hk : i0.nk = i1.nk := I.tag _ _ (by rw [(hR.real0 hd0).2, (hR.real1 hd1).2, hn])
    apply hne; rw [hR.nf0, hR.nf1, hk, hn, hp]
  · have hv := hR.value x
    rw [valOf_reals x i0 i1 hR.zero0 hR.zero1] at hv
    have := valOf_nonneg x r.outs
    omega

end Formal.Nox.Shield
