/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The v5 attestation path (`nonos-attest-path/src/v5/path.rs`): a leaf enrolled
at a slot of a 256-slot tree, `leaf_at = compress [NONOSLV3, d0, d1, d2]
[d3, kind, slot + 1, 0]`, and `verify_v5`, which rebuilds that leaf from the
context, folds exactly eight siblings by the slot bits (bit `k` set: the node
at level `k` is the right child) and compares with the root.

Lane 6 holds `slot + 1`, never zero, and the slot-free leaf of `V4.leaf` holds
zero there. With collision resistance (`V4.Injective2`, a hypothesis where it
is used, never an axiom):

* `leafAt_binds`: one v5 leaf names one context digest, one kind, one slot;
* `leafAt_ne_leaf`: no v5 leaf, slot 0 included, equals a slot-free leaf;
* `fold_binds`: at one slot, a root fixes the leaf and all eight siblings, so
  two contexts that fold to one root at one slot are one context and kind;
* `opens_at_slot`: in a tree whose enrollment wrote each leaf with its own
  `slot + 1` (`Enrolled`), any leaf preimage that opens under the root at
  position `p` carries `p + 1` in lane 6, the domain in lane 0 and zero in
  lane 7, so a path at one position never opens the leaf of another.

Inner nodes are `compress` of two free digests, with no domain of their own,
so no lemma here separates a node from a leaf by its value: the gate keeps
them apart by taking no leaf value at all, rebuilding the leaf from the
context, and folding a fixed depth (`verify_rebuilds`).
-/

import Formal.Nox.V4

namespace Formal.Nox.AttestSlot

open Formal.Nox.V4

/-- Every tree a v5 trailer opens has 256 slots. -/
def DEPTH : Nat := 8

/-- `leaf_at`: the leaf of a context digest as `kind`, enrolled at `slot`. -/
def leafAt (compress : Word4 → Word4 → Word4) (d : Word4) (kind slot : Nat) : Word4 :=
  compress (LEAF_DOMAIN, d.1, d.2.1, d.2.2.1) (d.2.2.2, kind, slot + 1, 0)

/-- The fold of `verify_v5`: level `k` takes sibling `k`, the node on the
    right when bit `k` of the slot is set. -/
def fold (compress : Word4 → Word4 → Word4) (slot : Nat) : Nat → Word4 → List Word4 → Word4
  | _, node, [] => node
  | k, node, s :: rest =>
    fold compress slot (k + 1) (if slot / 2 ^ k % 2 = 1 then compress s node else compress node s) rest

/-- `verify_v5` on the context digest it computed, a kind other than padding,
    the slot byte and the eight siblings of the trailer, against a root. -/
def verify (compress : Word4 → Word4 → Word4) (root d : Word4) (kind slot : Nat)
    (sibs : List Word4) : Prop :=
  validKind kind ∧ slot < 2 ^ DEPTH ∧ sibs.length = DEPTH ∧
    fold compress slot 0 (leafAt compress d kind slot) sibs = root

/-- **One v5 leaf names one context digest, one kind and one slot.** -/
theorem leafAt_binds (c : Word4 → Word4 → Word4) (inj : Injective2 c) (d d' : Word4)
    (k k' s s' : Nat) (h : leafAt c d k s = leafAt c d' k' s') : d = d' ∧ k = k' ∧ s = s' := by
  obtain ⟨h1, h2⟩ := inj _ _ _ _ h
  obtain ⟨a, b, e, f⟩ := d; obtain ⟨a', b', e', f'⟩ := d'
  simp only [Prod.mk.injEq] at h1 h2
  exact ⟨by simp [h1.2.1, h1.2.2.1, h1.2.2.2, h2.1], h2.2.1, by omega⟩

/-- **No v5 leaf equals a slot-free leaf**, slot 0 included: lane 6 is
    `slot + 1` in one and zero in the other. -/
theorem leafAt_ne_leaf (c : Word4 → Word4 → Word4) (inj : Injective2 c) (d d' : Word4)
    (k k' s : Nat) : leafAt c d k s ≠ leaf c d' k' := by
  intro h
  obtain ⟨-, h2⟩ := inj _ _ _ _ h
  simp only [Prod.mk.injEq] at h2
  omega

/-- At one slot, equal folds of equal length have equal starts and siblings. -/
theorem fold_inj (c : Word4 → Word4 → Word4) (inj : Injective2 c) (slot : Nat) :
    ∀ (k : Nat) (n n' : Word4) (ss ss' : List Word4), ss.length = ss'.length →
      fold c slot k n ss = fold c slot k n' ss' → n = n' ∧ ss = ss'
  | _, _, _, [], [], _, h => ⟨h, rfl⟩
  | k, n, n', s :: rest, s' :: rest', hl, h => by
    simp only [fold] at h
    obtain ⟨hn, hr⟩ := fold_inj c inj slot (k + 1) _ _ rest rest'
      (by simpa using hl) h
    subst hr
    by_cases b : slot / 2 ^ k % 2 = 1
    · simp only [if_pos b] at hn
      obtain ⟨e1, e2⟩ := inj _ _ _ _ hn
      exact ⟨e2, by rw [e1]⟩
    · simp only [if_neg b] at hn
      obtain ⟨e1, e2⟩ := inj _ _ _ _ hn
      exact ⟨e1, by rw [e2]⟩
  | _, _, _, [], _ :: _, hl, _ => by simp at hl
  | _, _, _, _ :: _, [], hl, _ => by simp at hl

/-- **At one slot, a root fixes the leaf and every sibling**: two contexts that
    the gate admits at one slot under one root are one context digest and one
    kind, with one path. -/
theorem fold_binds (c : Word4 → Word4 → Word4) (inj : Injective2 c) (root d d' : Word4)
    (k k' slot : Nat) (sibs sibs' : List Word4) (h : verify c root d k slot sibs)
    (h' : verify c root d' k' slot sibs') : d = d' ∧ k = k' ∧ sibs = sibs' := by
  obtain ⟨-, -, hl, hf⟩ := h
  obtain ⟨-, -, hl', hf'⟩ := h'
  obtain ⟨hn, hs⟩ := fold_inj c inj slot 0 _ _ sibs sibs' (by rw [hl, hl']) (hf.trans hf'.symm)
  obtain ⟨hd, hk, -⟩ := leafAt_binds c inj d d' k k' slot slot hn
  exact ⟨hd, hk, hs⟩

/-- The enrollment invariant: every slot `p` of the tree holds the leaf of
    some context and kind at `p`, its own `slot + 1` in lane 6, and folds to
    the root by its eight siblings. -/
def Enrolled (c : Word4 → Word4 → Word4) (root : Word4) : Prop :=
  ∀ p, p < 2 ^ DEPTH → ∃ d k sibs, sibs.length = DEPTH ∧ fold c p 0 (leafAt c d k p) sibs = root

/-- **A leaf that opens at position `p` carries `p + 1` in lane 6.** Under the
    root of an enrolled tree, a leaf preimage `[a | b]` that folds to the root
    at position `p` by eight siblings is the enrolled leaf at `p`, so `b` holds
    `p + 1` in lane 6 and zero in lane 7, and `a` starts with the leaf domain. -/
theorem opens_at_slot (c : Word4 → Word4 → Word4) (inj : Injective2 c) (root : Word4)
    (en : Enrolled c root) (p : Nat) (hp : p < 2 ^ DEPTH) (a b : Word4) (sibs : List Word4)
    (hl : sibs.length = DEPTH) (h : fold c p 0 (c a b) sibs = root) :
    b.2.2.1 = p + 1 ∧ b.2.2.2 = 0 ∧ a.1 = LEAF_DOMAIN := by
  obtain ⟨d, k, sibs', hl', hf⟩ := en p hp
  obtain ⟨hn, -⟩ := fold_inj c inj p 0 _ _ sibs sibs' (by rw [hl, hl']) (h.trans hf.symm)
  obtain ⟨ha, hb⟩ := inj _ _ _ _ hn
  subst ha hb
  exact ⟨rfl, rfl, rfl⟩

/-- **The gate takes no leaf value**: what it folds is the leaf it rebuilds
    from the context, at the slot the trailer names, over exactly eight
    levels; padding opens nothing. -/
theorem verify_rebuilds (c : Word4 → Word4 → Word4) (root d : Word4) (k slot : Nat)
    (sibs : List Word4) (h : verify c root d k slot sibs) :
    k ≠ 2 ∧ sibs.length = 8 ∧ fold c slot 0 (leafAt c d k slot) sibs = root := by
  obtain ⟨hk, -, hl, hf⟩ := h
  refine ⟨?_, hl, hf⟩
  rcases hk with hk | hk | hk <;> omega

end Formal.Nox.AttestSlot
