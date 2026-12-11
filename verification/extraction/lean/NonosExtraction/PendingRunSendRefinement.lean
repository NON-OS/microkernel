/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When the encrypted block layer sends a held run of sectors, on the extracted
code of `src/fs/cryptoblock/pending_rule.rs`.

Writes are gathered into one run of consecutive sectors and sent as a single
request. A sector may join only if it is the next one after the run and the
run is below its cap; otherwise the run goes first. The theorems: an empty run
is never sent; a run is kept open exactly when the new sector follows its last
one and it is still below the cap; so a joined run is always contiguous and
never longer than the cap, and a run whose end would pass the top of the LBA
space is always sent rather than wrapped onto sector zero.
-/

import NonosExtraction.CryptoblockPendingRule

open Aeneas Aeneas.Std Result
open nonos_x_cryptoblock_pending_rule

set_option linter.hashCommand false

namespace NonosExtraction.PendingRunSend

/-- An empty run is never sent. -/
theorem empty_never_sent (start at1 cap : Std.U64) :
    pending_rule.must_send start 0#u64 at1 cap = ok false := by
  unfold pending_rule.must_send; simp

/-- **The rule.** A held run stays open exactly when the new sector is the one
    after its last and the run is below the cap. -/
theorem stays_open_iff (start held at1 cap : Std.U64) (hheld : held.val ≠ 0) :
    pending_rule.must_send start held at1 cap =
      ok (!(start.val + held.val = at1.val ∧ held.val < cap.val)) := by
  have h0 : held ≠ 0#u64 := fun e => hheld (by rw [e]; rfl)
  have hmax : U64.max = 2 ^ 64 - 1 := by rw [U64.max_eq]; rfl
  have hspec := U64.checked_add_bv_spec start held
  unfold pending_rule.must_send
  simp only [h0, if_false, lift, bind_tc_ok]
  cases hc : U64.checked_add start held with
  | none =>
    rw [hc] at hspec
    have hat : at1.val < 2 ^ 64 := at1.bv.isLt
    simp only [bind_tc_ok, Bool.false_eq_true, if_false]
    congr 1
    rw [hmax] at hspec
    have : ¬ start.val + held.val = at1.val := by omega
    simp [this]
  | some next =>
    rw [hc] at hspec
    obtain ⟨-, hv, -⟩ := hspec
    simp only [bind_tc_ok]
    by_cases hf : next = at1
    · have hfv : start.val + held.val = at1.val := by rw [← hv, hf]
      simp only [hf, decide_true, if_true]
      congr 1
      by_cases hc2 : held.val < cap.val
      · have : ¬ held >= cap := fun e => by
          have := (UScalar.le_equiv cap held).1 e; omega
        simp [this, hfv, hc2]
      · have : held >= cap := (UScalar.le_equiv cap held).2 (by omega)
        simp [this, hfv, hc2]
    · have hfv : start.val + held.val ≠ at1.val := fun e =>
        hf (UScalar.eq_of_val_eq (by rw [hv]; exact e))
      simp only [hf, decide_false, Bool.false_eq_true, if_false]
      congr 1
      simp [hfv]

/-- A run at its cap is always sent. -/
theorem full_run_sent (start held at1 cap : Std.U64) (hheld : held.val ≠ 0)
    (hcap : cap.val ≤ held.val) :
    pending_rule.must_send start held at1 cap = ok true := by
  rw [stays_open_iff start held at1 cap hheld]
  congr 1; simp; omega

#print axioms NonosExtraction.PendingRunSend.empty_never_sent
#print axioms NonosExtraction.PendingRunSend.stays_open_iff
#print axioms NonosExtraction.PendingRunSend.full_run_sent

end NonosExtraction.PendingRunSend
