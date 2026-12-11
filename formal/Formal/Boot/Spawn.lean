/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors
SPDX-License-Identifier: AGPL-3.0-or-later
-/
/- Properties of the capsules admitted by the spawn model. -/
import Formal.Boot.SpawnChecks

namespace Formal.Boot.Spawn

open Formal.Boot.Admit Formal.Nox.V4

variable (verify : Alg → Nat → Nat → Nat → Bool) (hash : Nat → Nat) (globOk : Nat → Nat → Bool)
  (measure : Nat → Nat) (compress : Word4 → Word4 → Word4) (ctx : Nat → Nat → Nat → Word4)
  (root : Word4) (epoch imageCeiling : Nat)

variable {verify hash globOk measure compress ctx root epoch imageCeiling}

theorem spawn_measured {xs : List Running}
    (h : Reach verify hash globOk measure compress ctx root epoch imageCeiling xs) :
    ∀ x ∈ xs, x.req.manifest.payload = measure x.req.elf :=
  fun x hx => (gate_parts (reach_spawned verify hash globOk measure compress ctx root epoch imageCeiling h x hx).1).2.2.1

theorem spawn_caps {xs : List Running}
    (h : Reach verify hash globOk measure compress ctx root epoch imageCeiling xs) :
    ∀ x ∈ xs, ∀ i, i < 64 →
      let r := x.req
      let inst := install r.manifest.required r.manifest.optional r.granted
      (inst.testBit i = true → (r.manifest.required ||| r.manifest.optional).testBit i = true) ∧
      ((r.manifest.required ||| r.manifest.optional).testBit i = true → r.cert.ceiling.testBit i = true) ∧
      (inst.testBit i = true → imageCeiling.testBit i = true) ∧
      (r.granted.testBit i = true → (r.manifest.required ||| r.manifest.optional).testBit i = true) := by
  intro x hx i hi
  obtain ⟨g, ceil, _⟩ := reach_spawned verify hash globOk measure compress ctx root epoch imageCeiling h x hx
  obtain ⟨acc, used, _, gr⟩ := gate_parts g
  refine ⟨?_, ?_, ?_, ?_⟩
  · intro hb
    simp [install, Nat.testBit_or, Nat.testBit_and] at hb ⊢
    rcases hb with hb | hb
    · exact Or.inl hb
    · exact Or.inr hb.1
  · intro hb
    have := admit_caps_fit acc i hi
    rw [used] at this
    exact this hb
  · exact (within_iff _ _).1 ceil i hi
  · exact (within_iff _ _).1 gr i hi

theorem spawn_chain {xs : List Running}
    (h : Reach verify hash globOk measure compress ctx root epoch imageCeiling xs) :
    ∀ x ∈ xs, ∀ a ∈ required,
      (∃ k ∈ x.policy.keys, k.alg = a ∧ inWindow k x.now = true ∧
          ∃ g ∈ x.req.cert.taSigs, verify a k.pub x.req.cert.region g.sig = true) ∧
        ∃ g ∈ x.req.manifest.base.pubSigs, g.keyId ∉ x.policy.revokedPubKeys ∧
          ∃ k ∈ x.req.cert.pubKeys, k.keyId = g.keyId ∧ k.alg = a ∧
            verify a k.pub x.req.manifest.base.region g.sig = true :=
  fun x hx a ha =>
    admit_both (gate_parts (reach_spawned verify hash globOk measure compress ctx root epoch imageCeiling h x hx).1).1 a ha

theorem spawn_not_revoked {xs : List Running}
    (h : Reach verify hash globOk measure compress ctx root epoch imageCeiling xs) :
    ∀ x ∈ xs, x.req.cert.serial ∉ x.policy.revokedSerials ∧ x.req.cert.nonosId ∉ x.policy.revokedIds ∧
      x.policy.epoch ≤ x.req.cert.taEpoch :=
  fun x hx =>
    let ⟨a, b, e, _⟩ := admit_not_revoked
      (gate_parts (reach_spawned verify hash globOk measure compress ctx root epoch imageCeiling h x hx).1).1
    ⟨a, b, e⟩

theorem spawn_one_context (inj : Injective2 compress)
    (ctxInj : ∀ d d' q q' e, ctx d q e = ctx d' q' e → d = d' ∧ q = q') {xs : List Running}
    (h : Reach verify hash globOk measure compress ctx root epoch imageCeiling xs) :
    ∀ x ∈ xs, ∀ y ∈ xs, x.req.slot = y.req.slot →
      measure x.req.elf = measure y.req.elf ∧ x.req.manifest.required = y.req.manifest.required := by
  intro x hx y hy hs
  obtain ⟨-, -, vx⟩ := reach_spawned verify hash globOk measure compress ctx root epoch imageCeiling h x hx
  obtain ⟨-, -, vy⟩ := reach_spawned verify hash globOk measure compress ctx root epoch imageCeiling h y hy
  rw [hs] at vx
  obtain ⟨hd, -, -⟩ := Formal.Nox.AttestSlot.fold_binds compress inj root _ _ _ _ _ _ _ vx vy
  exact ctxInj _ _ _ _ _ hd

/-- Not empty: a capsule is spawned, its trailer folding to the root. -/
theorem a_capsule_spawns :
    ∃ (verify : Alg → Nat → Nat → Nat → Bool) (hash : Nat → Nat) (globOk : Nat → Nat → Bool)
      (measure : Nat → Nat) (compress : Word4 → Word4 → Word4) (ctx : Nat → Nat → Nat → Word4)
      (root : Word4) (epoch imageCeiling : Nat) (xs : List Running),
      Reach verify hash globOk measure compress ctx root epoch imageCeiling xs ∧ xs ≠ [] := by
  let c : Word4 → Word4 → Word4 := fun a _ => a
  let sibs : List Word4 := List.replicate 8 (0, 0, 0, 0)
  let ctx : Nat → Nat → Nat → Word4 := fun _ _ _ => (0, 0, 0, 0)
  let root := Formal.Nox.AttestSlot.fold c 0 0 (Formal.Nox.AttestSlot.leafAt c (0, 0, 0, 0) CAPSULE 0) sibs
  let p : Policy := ⟨0, [⟨.ed25519, 1, 0, 0⟩, ⟨.mldsa65, 2, 0, 0⟩], [], [], []⟩
  let cert : Cert := ⟨7, 8, 1, 1, 0, 0, 10, [0], 3, [⟨5, .ed25519, 1⟩, ⟨6, .mldsa65, 2⟩],
    [⟨.ed25519, 0, 0⟩, ⟨.mldsa65, 0, 0⟩]⟩
  let m : KManifest := ⟨⟨9, 7, 0, 1, [⟨.ed25519, 5, 0⟩, ⟨.mldsa65, 6, 0⟩]⟩, 1, 0, 4, 2⟩
  let r : Request := ⟨cert, m, 4, 2, 1, true, 0, sibs⟩
  refine ⟨fun _ _ _ _ => true, id, fun _ _ => true, id, c, ctx, root, 0, 1, [⟨p, some 1, r⟩], ?_, by simp⟩
  refine Reach.spawn p (some 1) r Reach.init ⟨by decide, by decide, ?_⟩
  refine ⟨Or.inr (Or.inl rfl), by decide, by decide, rfl⟩

end Formal.Boot.Spawn
