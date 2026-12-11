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
  consent. This stop requires no unit in service and no stricter refusal.

- kernel_enters_only_with_flag, kernel_fails_closed: the kernel takes
  consent only from DMA_CONSENT (bit 17) in the handoff it was given. With
  no handoff or a clear bit, a boot without a unit stops.

A build without the allowlist stops even when the handoff carries consent.

Out of scope: that consent comes only from the boot menu, through a
boot-service-only firmware variable handed over as DMA_CONSENT. That is the
loader and those of the handoff, not those of this rule.
-/

namespace Formal.Cap.DmaConsent

def enters (built unit refusing consent : Bool) : Bool :=
  built && !unit && !refusing && consent

def wantsConsent (built unit refusing consent : Bool) : Bool :=
  !unit && !refusing && !(built && consent)

theorem unbuilt_needs_protection (consent : Bool) :
    wantsConsent false false false consent = true := rfl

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
    u = false ∧ r = false ∧ (b && c) = false := by
  cases b <;> cases u <;> cases r <;> cases c <;> simp_all [wantsConsent]

theorem never_both (b u r c : Bool) :
    (enters b u r c && wantsConsent b u r c) = false := by
  cases b <;> cases u <;> cases r <;> cases c <;> rfl

/-- DMA_CONSENT, bit 17 of the handoff flags (src/boot/handoff/types/constants.rs). -/
def DMA_CONSENT : Nat := 2 ^ 17

/-- What the kernel takes as consent (no_iommu.rs): the handoff is there and
    carries DMA_CONSENT. No handoff, or no bit, is no consent. -/
def kernelConsent (handoff : Option Nat) : Bool :=
  match handoff with
  | some flags => flags &&& DMA_CONSENT != 0
  | none => false

/-- The kernel admits unconfined DMA only when the handoff it was given has
    DMA_CONSENT set. -/
theorem kernel_enters_only_with_flag (built unit refusing : Bool) (h : Option Nat)
    (he : enters built unit refusing (kernelConsent h) = true) :
    ∃ flags, h = some flags ∧ flags &&& DMA_CONSENT ≠ 0 := by
  cases h with
  | none =>
    simp [kernelConsent] at he
    cases built <;> cases unit <;> cases refusing <;> simp [enters] at he
  | some flags =>
    refine ⟨flags, rfl, ?_⟩
    cases built <;> cases unit <;> cases refusing <;> simp_all [enters, kernelConsent]

/-- Fails closed: with no handoff, or a handoff without the bit, the kernel
    never takes the posture; where it would apply, it stops for consent. -/
theorem kernel_fails_closed (built unit refusing : Bool) (h : Option Nat)
    (hn : ∀ flags, h = some flags → flags &&& DMA_CONSENT = 0) :
    enters built unit refusing (kernelConsent h) = false ∧
    wantsConsent built unit refusing (kernelConsent h) = (!unit && !refusing) := by
  have hc : kernelConsent h = false := by
    cases h with
    | none => rfl
    | some flags => simp [kernelConsent, hn flags rfl]
  rw [hc]
  cases built <;> cases unit <;> cases refusing <;> simp [enters, wantsConsent]

end Formal.Cap.DmaConsent
