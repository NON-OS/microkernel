/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Where the ghost base records objects** (F-6, F-7). `Created base S`:
an endpoint or notification `base` records as created sits at a pair `S`
holds, the pairs the allocator handed out, and an object of any other
kind sits at or above `2 ^ 64`. The capability core creates only the two
IPC kinds (`make_steps::root`, src/capabilities/core/make_steps.rs); the
objects of the other kinds are not in its tables, and the abstraction
numbers them above the 64-bit ids the allocator returns, whose generation
is below `2 ^ 48` (`pick_fresh`). `fresh_of_created`: an id `pick` hands
out is then not created. `created_mono` and `created_create`: the
premise survives more pairs and the creation of an IPC object at a pair
`S` holds.
-/
import NonosExtraction.PickFreshRefinement
import NonosExtraction.CapCoreCreateAsRefinement

open NonosExtraction.ObjList (idOf idOf_inj)

namespace NonosExtraction.CapCoreView

/-- The two kinds the capability core creates. -/
def IpcKind (k : Formal.Cap.Kind) : Prop := k = .endpoint ∨ k = .notification

def Created (base : Formal.Cap.St) (S : Nat → Nat → Prop) : Prop :=
  ∀ o k r, base.created o = some (k, r) →
    (IpcKind k → ∃ g i, o = idOf g i ∧ i < 65536 ∧ S g i) ∧ (¬ IpcKind k → 2 ^ 64 ≤ o)

theorem created_mono {base : Formal.Cap.St} {S S' : Nat → Nat → Prop} (hc : Created base S)
    (hS : ∀ g i, S g i → S' g i) : Created base S' := by
  intro o k r e
  obtain ⟨h1, h2⟩ := hc o k r e
  refine ⟨fun hk => ?_, h2⟩
  obtain ⟨g, i, ho, hi, hs⟩ := h1 hk
  exact ⟨g, i, ho, hi, hS g i hs⟩

theorem fresh_of_created {base : Formal.Cap.St} {S : Nat → Nat → Prop} {o g i : Nat}
    (hc : Created base S) (hid : o = idOf g i) (hlt : i < 65536) (hg : g < 2 ^ 48)
    (hn : ¬ S g i) : base.created o = none := by
  cases e : base.created o with
  | none => rfl
  | some kr =>
    obtain ⟨k, r⟩ := kr
    obtain ⟨h1, h2⟩ := hc o k r e
    by_cases hk : IpcKind k
    · obtain ⟨g', i', e', hi', hs⟩ := h1 hk
      obtain ⟨rfl, rfl⟩ := idOf_inj hlt hi' (hid.symm.trans e')
      exact absurd hs hn
    · have h64 : 18446744073709551616 ≤ g * 65536 + i := by
        have := h2 hk; rw [hid] at this; exact this
      have : g < 281474976710656 := hg
      omega

theorem created_create {base : Formal.Cap.St} {S : Nat → Nat → Prop} {c o g i r : Nat}
    {kind : Formal.Cap.Kind} (hc : Created base S) (hk : IpcKind kind) (hid : o = idOf g i)
    (hlt : i < 65536) (hs : S g i) : Created (createBase base c o kind r) S := by
  intro o' k' r' e
  simp only [createBase, Formal.Cap.setF] at e
  by_cases ho : o' = o
  · rw [if_pos ho] at e
    injection e with e; injection e with ek er; subst ek
    exact ⟨fun _ => ⟨g, i, ho.trans hid, hlt, hs⟩, fun hn => absurd hk hn⟩
  · rw [if_neg ho] at e
    exact hc o' k' r' e

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.created_mono
#print axioms NonosExtraction.CapCoreView.fresh_of_created
#print axioms NonosExtraction.CapCoreView.created_create
