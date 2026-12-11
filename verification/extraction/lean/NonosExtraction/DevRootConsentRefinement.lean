/-
  A developer root is enrolled only when the person at the console typed
  the code the kernel showed there, proved on the extracted kernel code
  (src/security/dev_roots/pending_rule.rs). The code is written to the
  console alone (consent.rs), so a root that comes back from `redeem`
  is one a person looking at the machine confirmed.

  - redeem_root_only_on_code: `redeem` never fails, and it returns a
    root only when an enrolment was waiting and the answer is its code;
    that root is the waiting one.
  - redeem_clears: after any answer, right or wrong, nothing is waiting,
    so one request gets one answer and a caller cannot sit and guess.
-/
import NonosExtraction.ModSecurityDevRootsPendingRule.Funs
open Aeneas Aeneas.Std Result
open nonos_m_security_dev_roots_pending_rule
namespace NonosExtraction.DevRootConsentRefinement

theorem redeem_root_only_on_code (p : security.dev_roots.pending_rule.Pending) (answer : Std.U32) :
    ∃ r p', security.dev_roots.pending_rule.Pending.redeem p answer = ok (r, p') ∧
      ∀ root, r = some root → p.live = true ∧ p.challenge = answer ∧ root = p.root := by
  unfold security.dev_roots.pending_rule.Pending.redeem
  by_cases hl : p.live <;> simp only [hl, ↓reduceIte]
  · by_cases hc : p.challenge = answer <;> simp [hc]
  · simp

theorem redeem_clears (p : security.dev_roots.pending_rule.Pending) (answer : Std.U32) :
    ∃ r p', security.dev_roots.pending_rule.Pending.redeem p answer = ok (r, p') ∧
      p'.live = false := by
  unfold security.dev_roots.pending_rule.Pending.redeem
  by_cases hl : p.live <;> simp only [hl, ↓reduceIte]
  · by_cases hc : p.challenge = answer <;> simp [hc]
  · simp [hl]

#print axioms NonosExtraction.DevRootConsentRefinement.redeem_root_only_on_code
#print axioms NonosExtraction.DevRootConsentRefinement.redeem_clears
end NonosExtraction.DevRootConsentRefinement
