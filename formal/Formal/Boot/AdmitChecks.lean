/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What one admission check (`Admit.accepts`) gives, read off the checks of
nonos-sign/src/verify: the manifest names the certificate, each required
algorithm verifies twice (trust anchor over the certificate, publisher over
the manifest), nothing used is revoked, and the caps fit the ceiling. With
the signatures unforgeable for one of the two algorithms, the holders of the
keys signed; with the hash free of collisions, one manifest names one
certificate.
-/
import Formal.Boot.Admit

namespace Formal.Boot.Admit

variable {verify : Alg → Nat → Nat → Nat → Bool} {hash : Nat → Nat} {globOk : Nat → Nat → Bool}
variable {p : Policy} {now : Option Nat} {c : Cert} {m : Manifest}

theorem admit_parts (h : accepts verify hash globOk p now c m = true) :
    certOk verify p c now = true ∧ manifestOk verify hash globOk p c m = true := by
  simpa [accepts] using h

theorem admit_names_cert (h : accepts verify hash globOk p now c m = true) :
    hash c.bytes = m.certId := by
  have := (admit_parts h).2
  simp [manifestOk] at this
  exact this.1.1.1

theorem admit_not_revoked (h : accepts verify hash globOk p now c m = true) :
    c.serial ∉ p.revokedSerials ∧ c.nonosId ∉ p.revokedIds ∧ p.epoch ≤ c.taEpoch ∧
      ∀ t, now = some t → c.validFrom ≤ t ∧ t < c.validUntil := by
  have := (admit_parts h).1
  simp [certOk] at this
  refine ⟨this.1.1.1.1.2, this.1.1.1.2, this.1.1.1.1.1, ?_⟩
  intro t ht
  have w := this.1.1.2
  subst ht
  simpa [certWindow] using w

theorem admit_caps_fit (h : accepts verify hash globOk p now c m = true) :
    ∀ i, i < 64 → m.used.testBit i = true → c.ceiling.testBit i = true := by
  have := (admit_parts h).2
  simp [manifestOk, capsFit] at this
  intro i hi hu
  have := this.1.2 i hi
  simp [hu] at this
  exact this

/-- Hybrid, both must verify: for each required algorithm, a policy key of
that algorithm, in its window, verifies the trust anchor signature over the
certificate, and a certificate key of that algorithm, not revoked, verifies
the publisher signature over the manifest. -/
theorem admit_both (h : accepts verify hash globOk p now c m = true) (a : Alg) (ha : a ∈ required) :
    (∃ k ∈ p.keys, k.alg = a ∧ inWindow k now = true ∧ ∃ s ∈ c.taSigs, verify a k.pub c.region s.sig = true) ∧
      ∃ s ∈ m.pubSigs, s.keyId ∉ p.revokedPubKeys ∧
        ∃ k ∈ c.pubKeys, k.keyId = s.keyId ∧ k.alg = a ∧ verify a k.pub m.region s.sig = true := by
  have hc := (admit_parts h).1
  have hm := (admit_parts h).2
  simp [certOk] at hc
  simp [manifestOk] at hm
  have ta := hc.2 a ha
  have pu := hm.2 a ha
  constructor
  · unfold taOk at ta
    split at ta
    · contradiction
    · rename_i s hs
      simp at ta
      obtain ⟨k, hk, ⟨hka, hw⟩, hv⟩ := ta
      exact ⟨k, hk, hka, hw, s, List.mem_of_find?_eq_some hs, hv⟩
  · unfold pubOk at pu
    simp at pu
    obtain ⟨s, hs, ⟨_, hr⟩, hf⟩ := pu
    split at hf
    · contradiction
    · rename_i k hk
      simp at hf
      have hkid := List.find?_some hk
      simp at hkid
      exact ⟨s, hs, hr, k, List.mem_of_find?_eq_some hk, hkid, hf.1, hf.2⟩

/-- With the signatures of `a` unforgeable (EUF-CMA, `Unforgeable`), an
admitted capsule was signed over its certificate by a trust anchor key of the
policy, and over its manifest by a key of its certificate. Either algorithm
alone suffices: the hybrid holds while one of the two schemes does. -/
theorem admit_signed (signed : Alg → Nat → Nat → Prop) (h : accepts verify hash globOk p now c m = true)
    (a : Alg) (ha : a ∈ required) (euf : Unforgeable verify signed a) :
    (∃ k ∈ p.keys, k.alg = a ∧ signed a k.pub c.region) ∧ ∃ k ∈ c.pubKeys, k.alg = a ∧ signed a k.pub m.region := by
  obtain ⟨⟨k, hk, hka, _, s, _, hv⟩, ⟨s', _, _, k', hk', _, hka', hv'⟩⟩ := admit_both h a ha
  exact ⟨⟨k, hk, hka, euf _ _ _ hv⟩, ⟨k', hk', hka', euf _ _ _ hv'⟩⟩

theorem admit_signed_hybrid (signed : Alg → Nat → Nat → Prop) (h : accepts verify hash globOk p now c m = true)
    (euf : Unforgeable verify signed .ed25519 ∨ Unforgeable verify signed .mldsa65) :
    ∃ a ∈ required, (∃ k ∈ p.keys, k.alg = a ∧ signed a k.pub c.region) ∧
      ∃ k ∈ c.pubKeys, k.alg = a ∧ signed a k.pub m.region := by
  rcases euf with e | e
  · exact ⟨.ed25519, by simp [required], admit_signed signed h _ (by simp [required]) e⟩
  · exact ⟨.mldsa65, by simp [required], admit_signed signed h _ (by simp [required]) e⟩

/-- With the hash free of collisions, a manifest admitted under two
certificates names the same certificate bytes under both. -/
theorem admit_one_cert (cr : ∀ x y, hash x = hash y → x = y) {c' : Cert}
    (h : accepts verify hash globOk p now c m = true) (h' : accepts verify hash globOk p now c' m = true) :
    c.bytes = c'.bytes :=
  cr _ _ ((admit_names_cert h).trans (admit_names_cert h').symm)

end Formal.Boot.Admit
