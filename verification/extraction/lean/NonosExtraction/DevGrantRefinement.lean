/-
  `nonos dev grant`, proved on the extracted kernel code
  (src/security/dev_grants/grant_rule.rs).

  - after_grant_spec: `after_grant ceiling granted unit` never fails and is
    `(granted ||| unit) &&& ceiling`.
  - after_grant_within: whatever was granted before and whatever is asked,
    what an app is granted lies within the ceiling of its tag.
  - after_grant_adds: a grant asked within the ceiling, on grants within
    it, adds the unit and nothing else.
  - may_ask_within: a unit the rule lets a person be asked for is one the
    ceiling holds whole.
-/
import NonosExtraction.ModSecurityDevGrantsGrantRule.Funs
open Aeneas Aeneas.Std Result
namespace NonosExtraction.DevGrantRefinement
open nonos_m_security_dev_grants_grant_rule

theorem after_grant_spec (ceiling granted unit : Std.U64) :
    security.dev_grants.grant_rule.after_grant ceiling granted unit =
      ok ((granted ||| unit) &&& ceiling) := by
  simp [security.dev_grants.grant_rule.after_grant, lift]

theorem after_grant_within (ceiling granted unit : Std.U64) :
    ∃ x, security.dev_grants.grant_rule.after_grant ceiling granted unit = ok x ∧
      (x.bv &&& ~~~ceiling.bv) = 0#64 := by
  refine ⟨_, after_grant_spec ceiling granted unit, ?_⟩
  ext i hi
  simp only [UScalar.bv_and, UScalar.bv_or, BitVec.getElem_and, BitVec.getElem_or,
    BitVec.getElem_not, BitVec.getElem_zero]
  cases (ceiling.bv)[i] <;> simp

theorem after_grant_adds (ceiling granted unit : Std.U64)
    (hu : (unit.bv &&& ~~~ceiling.bv) = 0#64) (hg : (granted.bv &&& ~~~ceiling.bv) = 0#64) :
    security.dev_grants.grant_rule.after_grant ceiling granted unit = ok (granted ||| unit) := by
  rw [after_grant_spec]
  congr 1
  apply UScalar.eq_of_val_eq
  apply BitVec.toNat_inj.mpr
  ext i hi
  have h1 := congrArg (fun x : BitVec 64 => x[i]) hu
  have h2 := congrArg (fun x : BitVec 64 => x[i]) hg
  simp only [BitVec.getElem_and, BitVec.getElem_not, BitVec.getElem_zero] at h1 h2
  simp only [UScalar.bv_and, UScalar.bv_or, BitVec.getElem_and, BitVec.getElem_or]
  cases hc : (ceiling.bv)[i] <;> simp_all

theorem may_ask_within (ceiling unit : Std.U64)
    (h : security.dev_grants.grant_rule.may_ask ceiling unit = ok true) :
    ceiling &&& unit = unit := by
  unfold security.dev_grants.grant_rule.may_ask at h
  cases hl : security.dev_grants.grant_rule.listed unit with
  | ok b =>
    rw [hl] at h
    cases b <;> simp_all [lift]
  | fail e => rw [hl] at h; simp at h
  | div => rw [hl] at h; simp at h

#print axioms NonosExtraction.DevGrantRefinement.after_grant_spec
#print axioms NonosExtraction.DevGrantRefinement.after_grant_within
#print axioms NonosExtraction.DevGrantRefinement.after_grant_adds
#print axioms NonosExtraction.DevGrantRefinement.may_ask_within
end NonosExtraction.DevGrantRefinement
