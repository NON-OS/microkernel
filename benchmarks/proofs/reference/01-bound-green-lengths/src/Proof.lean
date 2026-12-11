import NonosExtraction.AgentRules

open Aeneas Aeneas.Std Result

namespace Proof

theorem goal : ∀ (p f n : Slice Bool), f.length ≠ p.length →
    nonos_x_agent_rules.rules.bound_green p f n = ok false := by
  intro p f n h
  unfold nonos_x_agent_rules.rules.bound_green
  have hne : (p.len != f.len) = true := by
    simp only [bne_iff_ne, ne_eq]
    intro heq
    apply h
    have := congrArg UScalar.val heq
    simp only [Slice.len_val] at this
    exact this.symm
  simp [hne]

end Proof
