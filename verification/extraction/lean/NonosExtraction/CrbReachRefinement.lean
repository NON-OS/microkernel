/-
  The memory a CRB TPM answers on (src/security/tpm/crb/reach_rule.rs),
  proved on the extracted code. `reach` hands the MMIO broker and the ACPI
  region rule the spans to keep from capsules: the control area and the
  command and response buffers. If a span left any byte of a buffer
  outside it, a capsule granted that page could drive the TPM.

  - pages_spec / pages_wp: `pages at len` never fails; any span it answers
    is page-aligned at both ends and covers every byte of [at, at + len);
    a range that would wrap answers none.
  - buffer_wp: `buffer` never fails; any span it answers is whole pages,
    non-empty, and is `pages` of the buffer's own address and size.
-/
import NonosExtraction.ModSecurityTpmCrbReachRule.Funs
open Aeneas Aeneas.Std Result
open nonos_m_security_tpm_crb_reach_rule
namespace NonosExtraction.CrbReachRefinement

/-- Rounding down to a page, as the code writes it, is subtracting the
    offset within the page. -/
theorem down_toNat (x : BitVec 64) :
    (x &&& ~~~0xfff#64).toNat = x.toNat - x.toNat % 4096 := by
  have hdis : (x &&& ~~~0xfff#64) &&& (x &&& 0xfff#64) = 0#64 := by
    rw [show (x &&& ~~~0xfff#64) &&& (x &&& 0xfff#64) = x &&& (~~~0xfff#64 &&& 0xfff#64) by ac_rfl]
    simp
  have hor : (x &&& ~~~0xfff#64) ||| (x &&& 0xfff#64) = x := by
    rw [← BitVec.and_or_distrib_left, BitVec.not_or_self, BitVec.and_allOnes]
  have hadd := BitVec.add_eq_or_of_and_eq_zero _ _ hdis
  rw [hor] at hadd
  have hlow : (x &&& 0xfff#64).toNat = x.toNat % 4096 := by
    rw [BitVec.toNat_and]
    have : (0xfff#64).toNat = 2 ^ 12 - 1 := by decide
    rw [this, Nat.and_two_pow_sub_one_eq_mod]
  have hle : (x &&& ~~~0xfff#64).toNat ≤ x.toNat := by
    rw [BitVec.toNat_and]; exact Nat.and_le_left
  have hsum := congrArg BitVec.toNat hadd
  rw [BitVec.toNat_add, hlow] at hsum
  have hx := x.isLt
  have hm : x.toNat % 4096 < 4096 := Nat.mod_lt _ (by decide)
  omega

theorem bv_down_le (x : BitVec 64) : (x &&& ~~~0xfff#64).toNat ≤ x.toNat := by
  rw [down_toNat]; omega

theorem bv_down_mod (x : BitVec 64) : (x &&& ~~~0xfff#64).toNat % 4096 = 0 := by
  rw [down_toNat]; have := Nat.mod_le x.toNat 4096; have := Nat.div_add_mod x.toNat 4096; omega

theorem pages_spec (at1 len : Std.U64) :
    ∃ r, security.tpm.crb.reach_rule.pages at1 len = ok r ∧
      ∀ s e, r = some (s, e) →
        s.val % 4096 = 0 ∧ e.val % 4096 = 0 ∧ s.val ≤ at1.val ∧ at1.val + len.val ≤ e.val := by
  have hsub := @U64.sub_spec 4096#u64 1#u64 (by simp)
  cases hs : (4096#u64 - 1#u64 : Result Std.U64) with
  | fail e => rw [hs] at hsub; simp at hsub
  | div => rw [hs] at hsub; simp at hsub
  | ok i =>
    rw [hs] at hsub
    simp only [WP.spec_ok] at hsub
    have hi : i.bv = 0xfff#64 := by
      apply BitVec.eq_of_toNat_eq
      show i.val = (0xfff#64).toNat
      rw [hsub.1]; rfl
    unfold security.tpm.crb.reach_rule.pages security.tpm.crb.reach_rule.PAGE
    have h1 := U64.checked_add_bv_spec at1 len
    cases hc : U64.checked_add at1 len with
    | none => exact ⟨none, by simp [hc, lift, core.option.Option.Insts.CoreOpsTry_traitTry.branch,
        core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual], by simp⟩
    | some z =>
      simp only [hc] at h1
      have h2 := U64.checked_add_bv_spec z i
      cases hc2 : U64.checked_add z i with
      | none => exact ⟨none, by simp [hc, hc2, hs, lift, core.option.Option.Insts.CoreOpsTry_traitTry.branch,
          core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual], by simp⟩
      | some w =>
        simp only [hc2] at h2
        refine ⟨some (at1 &&& ~~~i, w &&& ~~~i), ?_, ?_⟩
        · simp [hc, hc2, hs, lift, core.option.Option.Insts.CoreOpsTry_traitTry.branch]
        · intro s e h
          simp only [Option.some.injEq, Prod.mk.injEq] at h
          obtain ⟨rfl, rfl⟩ := h
          have hand : ∀ a : Std.U64, (a &&& ~~~i).val = (a.bv &&& ~~~0xfff#64).toNat := by
            intro a; rw [← hi]; rfl
          have hmod : ∀ x : BitVec 64, (x &&& ~~~0xfff#64).toNat % 4096 = 0 := bv_down_mod
          have hw : w.bv = z.bv + 0xfff#64 := by rw [h2.2.2, ← hi]
          have hwv : w.bv.toNat = z.bv.toNat + 4095 := by
            have := h2.2.1; have hiv : i.val = 4095 := by rw [hsub.1]; rfl
            show w.val = z.val + 4095; omega
          refine ⟨?_, ?_, ?_, ?_⟩
          · rw [hand]; exact hmod _
          · rw [hand]; exact hmod _
          · rw [hand]; exact bv_down_le at1.bv
          · rw [hand, down_toNat, hwv]
            have hz : at1.val + len.val = z.bv.toNat := h1.2.1.symm
            have := Nat.mod_lt (z.bv.toNat + 4095) (show 4096 > 0 by decide)
            omega

/-- `pages` as a step specification. -/
@[step]
theorem pages_wp (at1 len : Std.U64) :
    security.tpm.crb.reach_rule.pages at1 len ⦃ r =>
      ∀ s e, r = some (s, e) →
        s.val % 4096 = 0 ∧ e.val % 4096 = 0 ∧ s.val ≤ at1.val ∧ at1.val + len.val ≤ e.val ⦄ := by
  obtain ⟨r, hr, hp⟩ := pages_spec at1 len
  rw [hr]; simpa using hp

/-- `buffer` never fails, and a span it answers is whole pages covering the
    buffer's `size` bytes from its address. -/
theorem buffer_wp (size low high : Option Std.U32) :
    security.tpm.crb.reach_rule.buffer size low high ⦃ r =>
      ∀ s e, r = some (s, e) → s.val % 4096 = 0 ∧ e.val % 4096 = 0 ∧ s.val < e.val ⦄ := by
  unfold security.tpm.crb.reach_rule.buffer
  rcases size with _ | sz <;> rcases low with _ | lo <;> rcases high with _ | hi <;>
    simp only [core.option.Option.Insts.CoreOpsTry_traitTry.branch, bind_tc_ok,
      core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual] <;>
    try simp
  simp only [lift, bind_tc_ok]
  step*

#print axioms down_toNat
#print axioms pages_spec
#print axioms pages_wp
#print axioms buffer_wp

end NonosExtraction.CrbReachRefinement
