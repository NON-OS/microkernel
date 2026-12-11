/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors
SPDX-License-Identifier: AGPL-3.0-or-later
-/
/- Properties of the admitted capsules in each reachable state. -/
import Formal.Boot.AdmitState

namespace Formal.Boot.Admit

variable (verify : Alg → Nat → Nat → Nat → Bool) (hash : Nat → Nat) (globOk : Nat → Nat → Bool)
variable {verify hash globOk}

theorem reach_names_cert {s : State} (h : Reach verify hash globOk s) :
    ∀ x ∈ s.admitted, hash x.1.bytes = x.2.certId :=
  fun x hx => admit_names_cert (reach_passes verify hash globOk h x hx)

theorem reach_both {s : State} (h : Reach verify hash globOk s) :
    ∀ x ∈ s.admitted, ∀ a ∈ required,
      (∃ k ∈ s.policy.keys, k.alg = a ∧ inWindow k (some s.now) = true ∧
          ∃ g ∈ x.1.taSigs, verify a k.pub x.1.region g.sig = true) ∧
        ∃ g ∈ x.2.pubSigs, g.keyId ∉ s.policy.revokedPubKeys ∧
          ∃ k ∈ x.1.pubKeys, k.keyId = g.keyId ∧ k.alg = a ∧ verify a k.pub x.2.region g.sig = true :=
  fun x hx a ha => admit_both (reach_passes verify hash globOk h x hx) a ha

theorem reach_not_revoked {s : State} (h : Reach verify hash globOk s) :
    ∀ x ∈ s.admitted, x.1.serial ∉ s.policy.revokedSerials ∧ x.1.nonosId ∉ s.policy.revokedIds ∧
      s.policy.epoch ≤ x.1.taEpoch ∧ x.1.validFrom ≤ s.now ∧ s.now < x.1.validUntil := by
  intro x hx
  obtain ⟨a, b, e, w⟩ := admit_not_revoked (reach_passes verify hash globOk h x hx)
  exact ⟨a, b, e, w s.now rfl⟩

theorem reach_caps_fit {s : State} (h : Reach verify hash globOk s) :
    ∀ x ∈ s.admitted, ∀ i, i < 64 → x.2.used.testBit i = true → x.1.ceiling.testBit i = true :=
  fun x hx => admit_caps_fit (reach_passes verify hash globOk h x hx)

theorem reach_signed (signed : Alg → Nat → Nat → Prop)
    (euf : Unforgeable verify signed .ed25519 ∨ Unforgeable verify signed .mldsa65)
    {s : State} (h : Reach verify hash globOk s) :
    ∀ x ∈ s.admitted, ∃ a ∈ required, (∃ k ∈ s.policy.keys, k.alg = a ∧ signed a k.pub x.1.region) ∧
      ∃ k ∈ x.1.pubKeys, k.alg = a ∧ signed a k.pub x.2.region :=
  fun x hx => admit_signed_hybrid signed (reach_passes verify hash globOk h x hx) euf

/-- Not empty: with signatures that verify and an open policy, a capsule is
admitted. -/
theorem a_capsule_is_admitted :
    ∃ (verify : Alg → Nat → Nat → Nat → Bool) (hash : Nat → Nat) (globOk : Nat → Nat → Bool) (s : State),
      Reach verify hash globOk s ∧ s.admitted ≠ [] := by
  let p : Policy := ⟨0, [⟨.ed25519, 1, 0, 0⟩, ⟨.mldsa65, 2, 0, 0⟩], [], [], []⟩
  let c : Cert := ⟨7, 8, 1, 1, 0, 0, 10, [0], 3, [⟨5, .ed25519, 1⟩, ⟨6, .mldsa65, 2⟩],
    [⟨.ed25519, 0, 0⟩, ⟨.mldsa65, 0, 0⟩]⟩
  let m : Manifest := ⟨9, 7, 0, 1, [⟨.ed25519, 5, 0⟩, ⟨.mldsa65, 6, 0⟩]⟩
  refine ⟨fun _ _ _ _ => true, id, fun _ _ => true, ⟨p, 1, [(c, m)]⟩, ?_, by simp⟩
  exact Reach.step (Reach.init p 1) (Step.add ⟨p, 1, []⟩ c m (by decide))

end Formal.Boot.Admit
