/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The no-IOMMU posture rule (NKA-2026-030, src/memory/iommu/no_iommu_rule.rs).
With no remapping unit in service a device reaches all of memory, so a boot
takes the posture only when the build carries it, no unit is in service,
the boot does not refuse it (Hardened, Air-Gapped) and the person consented
in the boot menu. A boot that would take it but for the consent stops.

- enters_needs_consent: no boot takes the posture without consent.
- refusing_never_enters, hardened_never_enters, air_gapped_never_enters:
  a refusing boot, Hardened or Air-Gapped, never takes it, consent or not.
- unit_never_enters, unbuilt_never_enters: nor does a boot with a unit in
  service, or a build without the posture.
- enters_xor_wants: when the posture applies (built, no unit, not
  refusing), the boot either takes it or stops for consent, never both and
  never neither.
- never_both, wants_only_when_applies: no boot both takes it and stops for
  consent, and it stops for consent only when the posture applies.

Out of scope: that consent comes only from the boot menu, through a
boot-service-only firmware variable handed over as DMA_CONSENT. That is the
loader's and the handoff's, not this rule's.
-/

namespace Formal.Cap.DmaConsent

def enters (built unit refusing consent : Bool) : Bool :=
  built && !unit && !refusing && consent

def wantsConsent (built unit refusing consent : Bool) : Bool :=
  built && !unit && !refusing && !consent

def refusingBoot (hardened airGapped : Bool) : Bool := hardened || airGapped

theorem enters_needs_consent (b u r : Bool) : enters b u r false = false := by
  cases b <;> cases u <;> cases r <;> rfl

theorem refusing_never_enters (b u c : Bool) : enters b u true c = false := by
  cases b <;> cases u <;> cases c <;> rfl

theorem hardened_never_enters (b u c a : Bool) :
    enters b u (refusingBoot true a) c = false := by
  cases b <;> cases u <;> cases c <;> cases a <;> rfl

theorem air_gapped_never_enters (b u c h : Bool) :
    enters b u (refusingBoot h true) c = false := by
  cases b <;> cases u <;> cases c <;> cases h <;> rfl

theorem unit_never_enters (b r c : Bool) : enters b true r c = false := by
  cases b <;> cases r <;> cases c <;> rfl

theorem unbuilt_never_enters (u r c : Bool) : enters false u r c = false := by
  cases u <;> cases r <;> cases c <;> rfl

theorem enters_xor_wants (c : Bool) :
    (enters true false false c != wantsConsent true false false c) = true := by
  cases c <;> rfl

theorem wants_only_when_applies (b u r c : Bool) (h : wantsConsent b u r c = true) :
    b = true ∧ u = false ∧ r = false ∧ c = false := by
  cases b <;> cases u <;> cases r <;> cases c <;> simp_all [wantsConsent]

theorem never_both (b u r c : Bool) :
    (enters b u r c && wantsConsent b u r c) = false := by
  cases b <;> cases u <;> cases r <;> cases c <;> rfl

end Formal.Cap.DmaConsent
