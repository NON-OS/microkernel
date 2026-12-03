/-
  MkTpmOwner SEAL's decision (src/security/tpm/owner/seal_plan.rs), proved
  on the extracted code.

  `plan` is, on every input, the table below; so a whole seal (`Full`, the
  only plan that changes the owner's authValue) is planned only with the
  owner and the lockout both clear, the lockout-only finish only with the
  owner already set and the lockout clear, and both only on a floor pair that
  is the loader's and the person's consent. A set lockout always refuses.
  Whatever the state, the owner's authValue is never planned to change once
  set: no state with `owner_set` plans `Full`.
-/
import NonosExtraction.ModSecurityTpmOwnerSealPlan.Funs
open Aeneas Aeneas.Std Result
open nonos_m_security_tpm_owner_seal_plan
namespace NonosExtraction.SealPlanRefinement

open security.tpm.owner.seal_plan in
/-- The plan, written out. -/
def spec (owner_set lockout_set pair_ours consent : Bool) : Plan :=
  if lockout_set then .Refuse .AlreadySealed
  else if !pair_ours then .Refuse .PairNotOurs
  else if !consent then .Refuse .NoConsent
  else if owner_set then .FinishLockout
  else .Full

/-- `plan` never fails and is the table, on every input. -/
theorem plan_eq (o l p c : Bool) :
    security.tpm.owner.seal_plan.plan o l p c = ok (spec o l p c) := by
  cases o <;> cases l <;> cases p <;> cases c <;> rfl

/-- The lockout-only finish needs the owner set, the lockout clear, the pair
    ours and consent. -/
theorem finish_lockout_only_when (o l p c : Bool)
    (h : security.tpm.owner.seal_plan.plan o l p c = ok .FinishLockout) :
    o = true ∧ l = false ∧ p = true ∧ c = true := by
  rw [plan_eq] at h
  cases o <;> cases l <;> cases p <;> cases c <;> simp_all [spec]

/-- A whole seal needs the owner and lockout clear, the pair ours and
    consent. -/
theorem full_only_when (o l p c : Bool)
    (h : security.tpm.owner.seal_plan.plan o l p c = ok .Full) :
    o = false ∧ l = false ∧ p = true ∧ c = true := by
  rw [plan_eq] at h
  cases o <;> cases l <;> cases p <;> cases c <;> simp_all [spec]

/-- A set lockout refuses, before anything else is looked at. -/
theorem lockout_set_refuses (o p c : Bool) :
    security.tpm.owner.seal_plan.plan o true p c = ok (.Refuse .AlreadySealed) := by
  rw [plan_eq]; rfl

/-- An owner already set is never sealed again: no plan from such a state is
    `Full`, the only plan that changes the owner's authValue. -/
theorem owner_set_never_full (l p c : Bool) :
    security.tpm.owner.seal_plan.plan true l p c ≠ ok .Full := by
  rw [plan_eq]; cases l <;> cases p <;> cases c <;> simp [spec]

/-- Without the pair or without consent, nothing is sent. -/
theorem no_pair_or_no_consent_refuses (o l p c : Bool) (h : p = false ∨ c = false) :
    ∃ r, security.tpm.owner.seal_plan.plan o l p c = ok (.Refuse r) := by
  rw [plan_eq]
  rcases h with h | h <;> subst h <;> cases o <;> cases l <;> simp [spec] <;> cases p <;> simp

#print axioms plan_eq
#print axioms finish_lockout_only_when
#print axioms full_only_when
#print axioms lockout_set_refuses
#print axioms owner_set_never_full
#print axioms no_pair_or_no_consent_refuses

end NonosExtraction.SealPlanRefinement
