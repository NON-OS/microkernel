/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The capability resolver the kernel calls**, on the extracted
`bits_to_caps` of `src/capabilities/bits.rs` (module
`ModCapabilitiesBits`). The kernel builds the capability list of a capsule from
its token word with `bits_to_caps`, which walks the 64 bits and maps each
set bit through `Capability::from_bit`.

- `bits_to_caps_spec`: the list is exactly the capabilities whose bit the
  word sets, in bit order (`selB`).
- `granting_resolves`: granting a capability and resolving the word yields
  it, for every capability of the enumeration. It fails exactly when a
  capability is missing from `from_bit`, the shape of the earlier
  `ForeignExec` defect.
- `resolving_is_sound`: nothing resolves that the word does not grant.
- `resolution_is_faithful` (both directions) and
  `empty_token_resolves_to_nothing`.

`bidx` is the bit each capability occupies, read off the extracted
`from_bit`; `bit_eq` shows it is the bit the `Capability::bit` of the kernel
sets. Axioms: the three standard ones only.
-/

import NonosExtraction.ModCapabilitiesBits.Funs
import Nonos.CapabilityBits

set_option linter.hashCommand false
open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_bits
namespace NonosExtraction.CapsBits

abbrev BCap := capabilities.types.defs.Capability

/-- The bit each capability occupies in the token word, as `from_bit` reads it. -/
def bidx : BCap → Nat
  | .CoreExec => 0
  | .IO => 1
  | .Network => 2
  | .IPC => 3
  | .Memory => 4
  | .Crypto => 5
  | .FileSystem => 6
  | .Hardware => 7
  | .Debug => 8
  | .Admin => 9
  | .RegisterService => 10
  | .GraphicsDisplayQuery => 11
  | .GraphicsSurfaceCreate => 12
  | .GraphicsSurfaceMap => 13
  | .GraphicsPresent => 14
  | .DeviceEnum => 15
  | .Driver => 16
  | .Mmio => 17
  | .Irq => 18
  | .Dma => 19
  | .Pio => 20
  | .InputSource => 21
  | .TimeSet => 22
  | .SpawnBroker => 23
  | .SpawnWindow => 24
  | .ProcessControl => 25
  | .StoreWrite => 26
  | .EnrolDevRoot => 27
  | .Keyring => 28
  | .Entropy => 29
  | .AppInstall => 30
  | .AttestRead => 31
  | .ForeignExec => 32
  | .LocalSign => 33
  | .StreamImport => 34
  | .DeviceSecret => 35
  | .InputConsumer => 36
  | .CameraCapture => 37
  | .MicrophoneCapture => 38
  | .ScreenCapture => 39
  | .UserFiles => 40
  | .AcpiOwner => 41
  | .PolicyPush => 42
  | .PowerControl => 43
  | .ProcessSpawn => 44
  | .Workbench => 45
  | .RawNetInject => 46
  | .RawNetCapture => 47
  | .DrivePackages => 48
  | .DriveModels => 49
  | .ThreadRedirect => 50
  | .Enrol => 51

/-- The capability at bit `j`, none past the enumeration. -/
def capAt : Nat → Option BCap
  | 0 => some .CoreExec
  | 1 => some .IO
  | 2 => some .Network
  | 3 => some .IPC
  | 4 => some .Memory
  | 5 => some .Crypto
  | 6 => some .FileSystem
  | 7 => some .Hardware
  | 8 => some .Debug
  | 9 => some .Admin
  | 10 => some .RegisterService
  | 11 => some .GraphicsDisplayQuery
  | 12 => some .GraphicsSurfaceCreate
  | 13 => some .GraphicsSurfaceMap
  | 14 => some .GraphicsPresent
  | 15 => some .DeviceEnum
  | 16 => some .Driver
  | 17 => some .Mmio
  | 18 => some .Irq
  | 19 => some .Dma
  | 20 => some .Pio
  | 21 => some .InputSource
  | 22 => some .TimeSet
  | 23 => some .SpawnBroker
  | 24 => some .SpawnWindow
  | 25 => some .ProcessControl
  | 26 => some .StoreWrite
  | 27 => some .EnrolDevRoot
  | 28 => some .Keyring
  | 29 => some .Entropy
  | 30 => some .AppInstall
  | 31 => some .AttestRead
  | 32 => some .ForeignExec
  | 33 => some .LocalSign
  | 34 => some .StreamImport
  | 35 => some .DeviceSecret
  | 36 => some .InputConsumer
  | 37 => some .CameraCapture
  | 38 => some .MicrophoneCapture
  | 39 => some .ScreenCapture
  | 40 => some .UserFiles
  | 41 => some .AcpiOwner
  | 42 => some .PolicyPush
  | 43 => some .PowerControl
  | 44 => some .ProcessSpawn
  | 45 => some .Workbench
  | 46 => some .RawNetInject
  | 47 => some .RawNetCapture
  | 48 => some .DrivePackages
  | 49 => some .DriveModels
  | 50 => some .ThreadRedirect
  | 51 => some .Enrol
  | _ => none

theorem capAt_bidx (c : BCap) : capAt (bidx c) = some c := by cases c <;> rfl

theorem bidx_lt (c : BCap) : bidx c < 52 := by cases c <;> decide

theorem pow_lt_u64 (k : Nat) (hk : k < 64) : 2 ^ k ≤ UScalar.cMax UScalarTy.U64 :=
  le_trans (Nat.pow_le_pow_right (by decide) (by omega : k ≤ 63)) (by decide)

theorem from_bit_ofNat : ∀ (k : Nat) (hk : k < 64),
    capabilities.types.defs.Capability.from_bit (UScalar.ofNat (2 ^ k) (pow_lt_u64 k hk)) = ok (capAt k)
  | 0, _ => rfl
  | 1, _ => rfl
  | 2, _ => rfl
  | 3, _ => rfl
  | 4, _ => rfl
  | 5, _ => rfl
  | 6, _ => rfl
  | 7, _ => rfl
  | 8, _ => rfl
  | 9, _ => rfl
  | 10, _ => rfl
  | 11, _ => rfl
  | 12, _ => rfl
  | 13, _ => rfl
  | 14, _ => rfl
  | 15, _ => rfl
  | 16, _ => rfl
  | 17, _ => rfl
  | 18, _ => rfl
  | 19, _ => rfl
  | 20, _ => rfl
  | 21, _ => rfl
  | 22, _ => rfl
  | 23, _ => rfl
  | 24, _ => rfl
  | 25, _ => rfl
  | 26, _ => rfl
  | 27, _ => rfl
  | 28, _ => rfl
  | 29, _ => rfl
  | 30, _ => rfl
  | 31, _ => rfl
  | 32, _ => rfl
  | 33, _ => rfl
  | 34, _ => rfl
  | 35, _ => rfl
  | 36, _ => rfl
  | 37, _ => rfl
  | 38, _ => rfl
  | 39, _ => rfl
  | 40, _ => rfl
  | 41, _ => rfl
  | 42, _ => rfl
  | 43, _ => rfl
  | 44, _ => rfl
  | 45, _ => rfl
  | 46, _ => rfl
  | 47, _ => rfl
  | 48, _ => rfl
  | 49, _ => rfl
  | 50, _ => rfl
  | 51, _ => rfl
  | 52, _ => rfl
  | 53, _ => rfl
  | 54, _ => rfl
  | 55, _ => rfl
  | 56, _ => rfl
  | 57, _ => rfl
  | 58, _ => rfl
  | 59, _ => rfl
  | 60, _ => rfl
  | 61, _ => rfl
  | 62, _ => rfl
  | 63, _ => rfl
  | k + 64, hk => absurd hk (by omega)

/-- `bidx` is the bit the `Capability::bit` of the kernel sets, so the index the
    theorems below use is that of the kernel. -/
theorem bit_eq (c : BCap) :
    capabilities.types.defs.Capability.bit c = ok (UScalar.ofNat (2 ^ bidx c) (pow_lt_u64 _ (by have := bidx_lt c; omega))) := by
  cases c <;> rfl

theorem from_bit_pow (v : Std.U64) (k : Nat) (hk : k < 64) (hv : v.val = 2 ^ k) :
    capabilities.types.defs.Capability.from_bit v = ok (capAt k) := by
  have : v = UScalar.ofNat (2 ^ k) (pow_lt_u64 k hk) := UScalar.eq_of_val_eq (by simp [hv])
  rw [this]; exact from_bit_ofNat k hk

theorem from_bit_zero (v : Std.U64) (hv : v.val = 0) :
    capabilities.types.defs.Capability.from_bit v = ok none := by
  have : v = 0#u64 := UScalar.eq_of_val_eq (by simp [hv])
  rw [this]; rfl

/-- The capabilities a token word grants among its first `n` bits, in bit order. -/
def selB (bits n : Nat) : List BCap :=
  (List.range n).filterMap (fun j => if bits.testBit j then capAt j else none)

theorem selB_succ (bits n : Nat) :
    selB bits (n + 1) = selB bits n ++ (if bits.testBit n then (capAt n).toList else []) := by
  unfold selB
  rw [List.range_succ, List.filterMap_append]
  congr 1
  cases hc : capAt n <;> by_cases h : bits.testBit n <;> simp [h, hc]

theorem bits_to_caps_loop_spec (bits : Std.U64) :
    capabilities.bits.bits_to_caps_loop bits (alloc.vec.Vec.new BCap) 0#i32 ⦃ out =>
      out.val = selB bits.val 64 ⦄ := by
  unfold capabilities.bits.bits_to_caps_loop
  apply loop.spec_decr_nat
    (measure := fun (st : (alloc.vec.Vec BCap) × Std.I32) => 64 - st.2.val.toNat)
    (inv := fun (st : (alloc.vec.Vec BCap) × Std.I32) =>
      0 ≤ st.2.val ∧ st.2.val ≤ 64 ∧ st.1.val.length ≤ st.2.val.toNat ∧
      st.1.val = selB bits.val st.2.val.toNat)
  · intro st hst
    obtain ⟨h0, h64, hlen, heq⟩ := hst
    unfold capabilities.bits.bits_to_caps_loop.body
    step*
    case _ =>
      rename_i hlt
      have ht : (st.2.val).toNat < 64 := by scalar_tac
      have hv1 : i1.val = 2 ^ (st.2.val).toNat := by
        rw [i1_post1, Nat.one_shiftLeft]; exact Nat.mod_eq_of_lt (by
          have := Nat.pow_lt_pow_right (by decide : 1 < 2) ht; simpa [U64.size, U64.numBits, UScalarTy.numBits] using this)
      have hv2 : i2.val = bits.val &&& 2 ^ (st.2.val).toNat := by
        rw [i2_post1]; simp [UScalar.val_and, hv1]
      rw [Nat.and_two_pow] at hv2
      have hcount : 64 - (st.2.val + 1).toNat < 64 - (st.2.val).toNat := by omega
      by_cases hb : bits.val.testBit (st.2.val).toNat
      · simp only [hb, Bool.toNat_true, one_mul] at hv2
        rw [from_bit_pow i2 _ ht hv2]
        simp only [bind_tc_ok]
        cases hc : capAt (st.2.val).toNat with
        | none =>
          simp only [bind_tc_ok]
          step*
          have hi3 : (i3.val).toNat = (st.2.val).toNat + 1 := by scalar_tac
          refine ⟨by scalar_tac, by scalar_tac, ?_, ?_, ?_⟩
          · rw [hi3]; omega
          · rw [hi3, selB_succ, if_pos hb, hc, ← heq]; simp
          · rw [hi3]; omega
        | some c =>
          simp only
          step*
          have hi3 : (i3.val).toNat = (st.2.val).toNat + 1 := by scalar_tac
          have hl1 : out1.val.length = st.1.val.length + 1 := by simp [out1_post]
          refine ⟨by scalar_tac, by scalar_tac, ?_, ?_, ?_⟩
          · rw [hi3, hl1]; omega
          · rw [hi3, selB_succ, if_pos hb, hc, ← heq, out1_post]; simp
          · rw [hi3]; omega
      · simp only [Bool.not_eq_true] at hb
        simp only [hb, Bool.toNat_false, zero_mul] at hv2
        rw [from_bit_zero i2 hv2]
        simp only [bind_tc_ok]
        step*
        have hi3 : (i3.val).toNat = (st.2.val).toNat + 1 := by scalar_tac
        refine ⟨by scalar_tac, by scalar_tac, ?_, ?_, ?_⟩
        · rw [hi3]; omega
        · rw [hi3, selB_succ, ← heq]; simp [hb]
        · rw [hi3]; omega

  · simp [selB]

theorem bidx_of_capAt {j : Nat} {c : BCap} (h : capAt j = some c) : bidx c = j := by
  unfold capAt at h
  split at h <;> first | (cases h; rfl) | cases h

theorem mem_selB (bits : Nat) (c : BCap) : c ∈ selB bits 64 ↔ bits.testBit (bidx c) = true := by
  unfold selB
  rw [List.mem_filterMap]
  constructor
  · rintro ⟨j, _, hj⟩
    by_cases hb : bits.testBit j = true
    · rw [if_pos hb] at hj; rw [bidx_of_capAt hj]; exact hb
    · rw [if_neg hb] at hj; cases hj
  · intro hb
    refine ⟨bidx c, List.mem_range.mpr (by have := bidx_lt c; omega), ?_⟩
    rw [if_pos hb, capAt_bidx]

/-- The resolver the kernel calls returns exactly the capabilities the word grants,
    in bit order. -/
theorem bits_to_caps_spec (bits : Std.U64) :
    capabilities.bits.bits_to_caps bits ⦃ out => out.val = selB bits.val 64 ⦄ := by
  unfold capabilities.bits.bits_to_caps
  exact bits_to_caps_loop_spec bits

theorem bits_to_caps_eq (bits : Std.U64) :
    ∃ out, capabilities.bits.bits_to_caps bits = ok out ∧ out.val = selB bits.val 64 :=
  WP.spec_imp_exists (bits_to_caps_spec bits)

/-- **Granting a capability and resolving the word yields it**, over the resolver the
    kernel calls (`bits_to_caps`), for every capability of the enumeration. -/
theorem granting_resolves (bits : Std.U64) (c : BCap)
    (hgrant : Nonos.CapabilityBits.capsOf bits.val (bidx c) = true) :
    ∃ out, capabilities.bits.bits_to_caps bits = ok out ∧ c ∈ out.val := by
  obtain ⟨out, hcall, hout⟩ := bits_to_caps_eq bits
  exact ⟨out, hcall, by rw [hout]; exact (mem_selB _ c).mpr hgrant⟩

/-- **Nothing resolves that the word does not grant**: a capsule resolved list
    never names authority its token lacks. -/
theorem resolving_is_sound (bits : Std.U64) :
    ∃ out, capabilities.bits.bits_to_caps bits = ok out ∧
      ∀ c ∈ out.val, Nonos.CapabilityBits.capsOf bits.val (bidx c) = true := by
  obtain ⟨out, hcall, hout⟩ := bits_to_caps_eq bits
  exact ⟨out, hcall, fun c hc => by rw [hout] at hc; exact (mem_selB _ c).mp hc⟩

/-- Resolution is exact in both directions. -/
theorem resolution_is_faithful (bits : Std.U64) (c : BCap) :
    ∃ out, capabilities.bits.bits_to_caps bits = ok out ∧
      (c ∈ out.val ↔ Nonos.CapabilityBits.capsOf bits.val (bidx c) = true) := by
  obtain ⟨out, hcall, hout⟩ := bits_to_caps_eq bits
  exact ⟨out, hcall, by rw [hout]; exact mem_selB _ c⟩

/-- An empty token resolves to nothing. -/
theorem empty_token_resolves_to_nothing :
    ∃ out, capabilities.bits.bits_to_caps 0#u64 = ok out ∧ out.val = [] := by
  obtain ⟨out, hcall, hout⟩ := bits_to_caps_eq 0#u64
  refine ⟨out, hcall, ?_⟩
  rw [hout]; unfold selB
  refine List.filterMap_eq_nil_iff.mpr ?_
  intro j _; simp

end NonosExtraction.CapsBits

#print axioms NonosExtraction.CapsBits.granting_resolves
#print axioms NonosExtraction.CapsBits.resolving_is_sound
#print axioms NonosExtraction.CapsBits.resolution_is_faithful
#print axioms NonosExtraction.CapsBits.empty_token_resolves_to_nothing
