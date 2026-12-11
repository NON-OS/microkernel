/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors
SPDX-License-Identifier: AGPL-3.0-or-later
-/
/- Reachability and the component checks used by the spawn proofs. -/
import Formal.Boot.SpawnState

namespace Formal.Boot.Spawn

open Formal.Boot.Admit Formal.Nox.V4

variable (verify : Alg → Nat → Nat → Nat → Bool) (hash : Nat → Nat) (globOk : Nat → Nat → Bool)
  (measure : Nat → Nat) (compress : Word4 → Word4 → Word4) (ctx : Nat → Nat → Nat → Word4)
  (root : Word4) (epoch imageCeiling : Nat)

theorem reach_spawned {xs : List Running}
    (h : Reach verify hash globOk measure compress ctx root epoch imageCeiling xs) :
    ∀ x ∈ xs, spawnOk verify hash globOk measure compress ctx root epoch imageCeiling x.policy x.now x.req := by
  induction h with
  | init => simp
  | spawn p now r _ ok ih =>
    intro x hx
    simp at hx
    rcases hx with rfl | hx
    · exact ok
    · exact ih x hx
  | exit x _ ih =>
    intro y hy
    apply ih y
    simp at hy ⊢
    rcases hy with hy | hy
    · exact Or.inl hy
    · exact Or.inr (Or.inr hy)

variable {verify hash globOk measure compress ctx root epoch imageCeiling}

theorem gate_parts {p : Policy} {now : Option Nat} {r : Request}
    (h : manifestGate verify hash globOk measure p now r = true) :
    accepts verify hash globOk p now r.cert r.manifest.base = true ∧
      r.manifest.base.used = (r.manifest.required ||| r.manifest.optional) ∧
      r.manifest.payload = measure r.elf ∧
      within r.granted (r.manifest.required ||| r.manifest.optional) = true := by
  simp [manifestGate] at h
  exact ⟨h.1.1.1.1.1, h.1.1.1.1.2, h.1.1.1.2, h.2⟩

theorem within_iff (a b : Nat) : within a b = true ↔ ∀ i, i < 64 → a.testBit i = true → b.testBit i = true := by
  simp [within]
  constructor
  · intro h i hi ha
    have := h i hi
    simp [ha] at this
    exact this
  · intro h i hi
    cases ha : a.testBit i
    · simp
    · simp [h i hi ha]

end Formal.Boot.Spawn
