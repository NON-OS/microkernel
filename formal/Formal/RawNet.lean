/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Raw network capabilities stay in lab builds.

`profile_gate::caps` applies `lab_net::spawn_lab_mask(_, lab)` to every
spawn's install and grant bound; extraction/lab-net proves that outside a lab
build that mask clears RawNetInject (bit 46) and RawNetCapture (bit 47) and
keeps every other bit. In this model that is the platform's `profileKeep`
having both bits clear. Under it, no capsule admission ever installs either
bit, whatever its manifest, certificate or grant asked for.
-/

import Formal.Admission
import Formal.Data.CapBits

namespace Formal

/-- A boot whose profile keeps neither raw network bit: every build but a
    lab build (`spawn_lab_mask(_, false)`). -/
def NoRawNet (P : Platform) : Prop :=
  P.profileKeep.testBit Data.capRawNetInject = false ∧
  P.profileKeep.testBit Data.capRawNetCapture = false

/-- On such a boot an admitted capsule holds neither raw network bit. -/
theorem admission_no_raw_net (P : Platform) (r : Request) (w : Caps)
    (hp : NoRawNet P) (h : admission P r = some w) :
    w.testBit Data.capRawNetInject = false ∧ w.testBit Data.capRawNetCapture = false := by
  unfold admission at h
  split at h
  · cases h
    exact ⟨by rw [Nat.testBit_and, hp.1, Bool.and_false],
           by rw [Nat.testBit_and, hp.2, Bool.and_false]⟩
  · cases h

/-- The two bits are 46 and 47, as `defs.rs` numbers them. -/
theorem raw_net_bits : Data.capRawNetInject = 46 ∧ Data.capRawNetCapture = 47 := ⟨rfl, rfl⟩

end Formal
