/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What two statements of `nox_verify` v4 (NON-OS/STARKs at a41bb8bb0dac) state
about their public words, the meaning an on-chain verifier relies on.

Attestation (`nox_verify/src/attest.rs`): nine words, the policy root (4),
the context digest (4) and the kind; it states that the leaf
`compress [NONOSLV3, d0, d1, d2] [d3, kind, 0, 0]` of that digest and kind is
under the root. The leaf is public, so this statement is not anonymous.

Activity (`stark_proofs/src/activity`): eighteen words; among them the week
`e`, the tag `T = compress [NOXACTV1, nk0, nk1, nk2] [nk3, e, 0, 0]` and the
key commitment `K = compress [NOXACTK1, nk0, nk1, nk2] [nk3, 0, 0, 0]` of a
private key `nk`. This is the tag shape `Anon.lean` specifies for NOX claims.

`compress` is a parameter. Where a theorem needs collision resistance it
takes injectivity as a hypothesis; nothing here is an axiom.
-/

namespace Formal.Nox.V4

/-- A four-lane digest, as the words a statement carries. -/
abbrev Word4 := Nat × Nat × Nat × Nat

def LEAF_DOMAIN : Nat := 0x4E4F4E4F534C5633
def ACTIVITY_DOMAIN : Nat := 0x4E4F584143545631
def KEY_DOMAIN : Nat := 0x4E4F584143544B31

/-- The attestation kinds a proof may carry: kernel, capsule, bootloader. -/
def validKind (k : Nat) : Prop := k = 0 ∨ k = 1 ∨ k = 3

def leaf (compress : Word4 → Word4 → Word4) (d : Word4) (kind : Nat) : Word4 :=
  compress (LEAF_DOMAIN, d.1, d.2.1, d.2.2.1) (d.2.2.2, kind, 0, 0)

/-- The root of a path: siblings with their side, `true` when the sibling is on
the left. -/
def foldPath (compress : Word4 → Word4 → Word4) (node : Word4) :
    List (Bool × Word4) → Word4
  | [] => node
  | (left, s) :: rest => foldPath compress (if left then compress s node else compress node s) rest

/-- The attestation statement for its nine words. -/
def Attests (compress : Word4 → Word4 → Word4) (root d : Word4) (kind : Nat) : Prop :=
  validKind kind ∧ ∃ path, foldPath compress (leaf compress d kind) path = root

def tag (compress : Word4 → Word4 → Word4) (nk : Word4) (week : Nat) : Word4 :=
  compress (ACTIVITY_DOMAIN, nk.1, nk.2.1, nk.2.2.1) (nk.2.2.2, week, 0, 0)

def keyCommitment (compress : Word4 → Word4 → Word4) (nk : Word4) : Word4 :=
  compress (KEY_DOMAIN, nk.1, nk.2.1, nk.2.2.1) (nk.2.2.2, 0, 0, 0)

/-- Collision resistance, as a hypothesis where it is used. -/
def Injective2 (compress : Word4 → Word4 → Word4) : Prop :=
  ∀ a b c d, compress a b = compress c d → a = c ∧ b = d

/-- A kind outside kernel, capsule and bootloader attests nothing. -/
theorem kind_restricted (c : Word4 → Word4 → Word4) (root d : Word4) (k : Nat)
    (h : Attests c root d k) : k = 0 ∨ k = 1 ∨ k = 3 := h.1

/-- With collision resistance, one leaf names one context digest and one
kind: a proof for a slot binds exactly the context and kind its words carry. -/
theorem leaf_binds (c : Word4 → Word4 → Word4) (inj : Injective2 c)
    (d d' : Word4) (k k' : Nat) (h : leaf c d k = leaf c d' k') : d = d' ∧ k = k' := by
  obtain ⟨h1, h2⟩ := inj _ _ _ _ h
  obtain ⟨a, b, e, f⟩ := d; obtain ⟨a', b', e', f'⟩ := d'
  simp only [Prod.mk.injEq] at h1 h2
  exact ⟨by simp [h1.2.1, h1.2.2.1, h1.2.2.2, h2.1], h2.2.1⟩

/-- With collision resistance, the tags of one key for two weeks differ, so the
weekly claims of one key are distinct and one week spends nothing of
another. -/
theorem weeks_independent (c : Word4 → Word4 → Word4) (inj : Injective2 c)
    (nk : Word4) (e e' : Nat) (h : e ≠ e') : tag c nk e ≠ tag c nk e' := by
  intro t
  obtain ⟨_, h2⟩ := inj _ _ _ _ t
  simp only [Prod.mk.injEq] at h2
  exact h h2.2.1

/-- With collision resistance, two keys never share a tag in one week. -/
theorem keys_independent (c : Word4 → Word4 → Word4) (inj : Injective2 c)
    (nk nk' : Word4) (e : Nat) (h : nk ≠ nk') : tag c nk e ≠ tag c nk' e := by
  intro t
  obtain ⟨h1, h2⟩ := inj _ _ _ _ t
  obtain ⟨a, b, d, f⟩ := nk; obtain ⟨a', b', d', f'⟩ := nk'
  simp only [Prod.mk.injEq] at h1 h2
  exact h (by simp [h1.2.1, h1.2.2.1, h1.2.2.2, h2.1])

/-- A tag is never a key commitment, nor a key commitment a tag: the two
domains differ. -/
theorem tag_not_key (c : Word4 → Word4 → Word4) (inj : Injective2 c)
    (nk nk' : Word4) (e : Nat) : tag c nk e ≠ keyCommitment c nk' := by
  intro t
  obtain ⟨h1, _⟩ := inj _ _ _ _ t
  simp [ACTIVITY_DOMAIN, KEY_DOMAIN] at h1

end Formal.Nox.V4
