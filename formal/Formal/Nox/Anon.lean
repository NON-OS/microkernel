/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What an anonymous NOX proof states, and what the contract does with it. A
bonded machine holds a secret; the bond commits to the leaf
`H [LEAF, secret, release]` under a Merkle root. A claim proves, without
naming the leaf, that some leaf under the root has a secret and a release,
that the release is published, and that the claim one-time tag is
`H [TAG, secret, ctx]` for the context of the claim (a bounty, a sealed test
suite, a work receipt). The contract accepts a claim only once per tag.

The hash `H` is a parameter, never an axiom. Where a theorem needs collision
resistance it takes injectivity of `H` as a hypothesis, so every use of the
assumption is visible. That the tag reveals nothing of the secret is a
property of the hash and the proof system, not of this model, and is not
claimed here.
-/

namespace Formal.Nox.Anon

/-- Domain words, so a leaf is never a tag. -/
def LEAF : Nat := 1
def TAG : Nat := 2

/-- One Merkle step: the sibling and whether the running node is on the right. -/
abbrev Step := Bool × Nat

/-- The root an authentication path reaches from a leaf. -/
def climb (H : List Nat → Nat) (node : Nat) : List Step → Nat
  | [] => node
  | (right, sib) :: rest => climb H (if right then H [sib, node] else H [node, sib]) rest

def leaf (H : List Nat → Nat) (secret release : Nat) : Nat := H [LEAF, secret, release]
def tag (H : List Nat → Nat) (secret ctx : Nat) : Nat := H [TAG, secret, ctx]

/-- What a valid proof establishes about its public inputs. -/
structure Witness (H : List Nat → Nat) (root ctx t : Nat) (published : Nat → Prop) where
  secret : Nat
  release : Nat
  path : List Step
  member : climb H (leaf H secret release) path = root
  live : published release
  tagged : t = tag H secret ctx

/-- The statement: some bonded machine running a published release made this
claim, under this context, with this tag. -/
def Statement (H : List Nat → Nat) (root ctx t : Nat) (published : Nat → Prop) : Prop :=
  Nonempty (Witness H root ctx t published)

/-- The contract record of tags already accepted. -/
abbrev Used := List Nat

/-- A claim is accepted when its proof verifies (`proof`, the verifier
answer for `Statement H root ctx t published`) and its tag is new; the tag
is recorded. `none` is a revert. -/
def accept (t : Nat) (proof : Prop) [Decidable proof] (used : Used) : Option Used :=
  if proof ∧ t ∉ used then some (t :: used) else none

theorem accept_records (t : Nat) (proof : Prop) [Decidable proof] (used used' : Used)
    (h : accept t proof used = some used') : proof ∧ t ∈ used' ∧ t ∉ used := by
  unfold accept at h; split at h <;> simp at h; subst h; rename_i hc
  exact ⟨hc.1, List.mem_cons_self _ _, hc.2⟩

/-- An accepted tag is never accepted again. -/
theorem no_second_accept (t : Nat) (proof : Prop) [Decidable proof] (used : Used)
    (h : t ∈ used) : accept t proof used = none := by
  unfold accept; rw [if_neg (fun hc => hc.2 h)]

/-- One machine, one claim per context: two statements for the same context
by the same secret carry the same tag, so the second is refused. -/
theorem one_claim_per_context (H : List Nat → Nat) (published : Nat → Prop)
    (root ctx t₁ t₂ : Nat) (w₁ : Witness H root ctx t₁ published)
    (w₂ : Witness H root ctx t₂ published) (same : w₁.secret = w₂.secret) : t₁ = t₂ := by
  rw [w₁.tagged, w₂.tagged, same]

/-- With a collision-free hash, distinct machines never share a tag for a
context, so no machine can spend the claim of another. -/
theorem distinct_machines_distinct_tags (H : List Nat → Nat)
    (inj : ∀ a b, H a = H b → a = b) (s₁ s₂ ctx : Nat) (h : s₁ ≠ s₂) :
    tag H s₁ ctx ≠ tag H s₂ ctx := by
  intro e; unfold tag at e
  have := inj _ _ e; simp at this; exact h this

/-- With a collision-free hash, the tags of the same machine for different
contexts differ, so a claim on one bounty spends nothing of another. -/
theorem contexts_independent (H : List Nat → Nat)
    (inj : ∀ a b, H a = H b → a = b) (s c₁ c₂ : Nat) (h : c₁ ≠ c₂) :
    tag H s c₁ ≠ tag H s c₂ := by
  intro e; unfold tag at e
  have := inj _ _ e; simp at this; exact h this

/-- With a collision-free hash, a tag is never a leaf: domain separation. -/
theorem tag_not_leaf (H : List Nat → Nat) (inj : ∀ a b, H a = H b → a = b)
    (s r s' c : Nat) : leaf H s r ≠ tag H s' c := by
  intro e; unfold leaf tag at e
  have := inj _ _ e; simp [LEAF, TAG] at this

/-- A statement names a published release: a claim from a machine running an
unpublished or withdrawn release has no witness. -/
theorem statement_release_live (H : List Nat → Nat) (published : Nat → Prop)
    (root ctx t : Nat) (h : Statement H root ctx t published) :
    ∃ r, published r := by
  obtain ⟨w⟩ := h; exact ⟨w.release, w.live⟩

end Formal.Nox.Anon
