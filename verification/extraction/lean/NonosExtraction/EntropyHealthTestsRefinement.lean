/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The continuous health tests on the entropy source of the CPU, on the extracted code
of `src/crypto/util/rng/entropy/health.rs`.

Every raw sample passes the repetition count test and the adaptive proportion
test of NIST SP 800-90B section 4.4 before it is credited. The source claims 4
bits a sample, so the repetition cutoff is 1 + ceil(20 / 4) = 6. The theorems:
the cutoff is 6; any alarm restarts the tests from scratch, forgetting every
pass, so a source that faults must prove itself again from zero; and a sample
that passes leaves the run of equal samples below six and the proportion count
below 62, with a repeat of the last sample extending the run by one, so a
sixth equal sample in a row never passes.
-/

import NonosExtraction.ModCryptoUtilRngEntropyHealth.Funs
open Aeneas Aeneas.Std Result
open nonos_m_crypto_util_rng_entropy_health

set_option linter.hashCommand false
namespace NonosExtraction.EntropyHealthTests
open crypto.util.rng.entropy.health

private theorem bind_ok {α β : Type} {m : Result α} {k : α → Result β} {v : β}
    (h : (m >>= k) = ok v) : ∃ a, m = ok a ∧ k a = ok v := by
  cases m with
  | ok a => exact ⟨a, rfl, h⟩
  | fail e => cases h
  | div => cases h

/-- **An alarm restarts the tests.** -/
theorem alarm_resets (s : Health) (x : Std.U8) (f : Fault) (s' : Health)
    (h : crypto.util.rng.entropy.health.Health.sample s x = ok (.Err f, s')) : Health.new = ok s' := by
  unfold Health.sample at h
  obtain ⟨b, -, h⟩ := bind_ok h
  obtain ⟨i, -, h⟩ := bind_ok h
  obtain ⟨⟨i1, i2⟩, -, h⟩ := bind_ok h
  obtain ⟨i3, -, h⟩ := bind_ok h
  obtain ⟨i4, -, h⟩ := bind_ok h
  obtain ⟨i5, -, h⟩ := bind_ok h
  obtain ⟨i6, -, h⟩ := bind_ok h
  obtain ⟨i7, -, h⟩ := bind_ok h
  split_ifs at h
  · obtain ⟨n, hn, h⟩ := bind_ok h
    simp only [ok.injEq, Prod.mk.injEq] at h
    rw [hn, h.2]
  · obtain ⟨n, hn, h⟩ := bind_ok h
    simp only [ok.injEq, Prod.mk.injEq] at h
    rw [hn, h.2]
  · simp [lift] at h

/-- The repetition cutoff for a 4-bit claim. -/
theorem rct_cutoff : RCT_CUTOFF = ok 6#u32 := by
  unfold RCT_CUTOFF CLAIMED_BITS core.num.U32.div_ceil Std.divCeil
  simp
  have := UScalar.add_equiv (1#u32) (5#u32)
  cases hz : (1#u32 + 5#u32) with
  | ok z =>
    rw [hz] at this; obtain ⟨-, hv, -⟩ := this
    show (1#u32 + 5#u32) = ok 6#u32
    rw [hz]; congr 1; apply UScalar.eq_of_val_eq; rw [hv]; rfl
  | fail e => rw [hz] at this; exact absurd (by decide) this
  | div => rw [hz] at this; exact this.elim

/-- **A sample that passes leaves a run under six and a count under 62.** A
    repeat of the last sample extends the run by one, so the sixth equal
    sample in a row never passes. -/
theorem pass_bounds (s : Health) (x : Std.U8) (s' : Health)
    (h : crypto.util.rng.entropy.health.Health.sample s x = ok (.Ok (), s')) :
    s'.run.val < 6 ∧ s'.count.val < 62 ∧ s'.last = some x ∧
      (s.last = some x → s'.run.val = s.run.val + 1) := by
  unfold Health.sample at h
  obtain ⟨b, hb, h⟩ := bind_ok h
  obtain ⟨i, hi, h⟩ := bind_ok h
  obtain ⟨⟨i1, i2⟩, -, h⟩ := bind_ok h
  obtain ⟨i3, -, h⟩ := bind_ok h
  obtain ⟨i4, -, h⟩ := bind_ok h
  obtain ⟨i5, -, h⟩ := bind_ok h
  obtain ⟨i6, -, h⟩ := bind_ok h
  obtain ⟨i7, h7, h⟩ := bind_ok h
  rw [rct_cutoff] at h7; cases h7
  split_ifs at h with hr hc
  · obtain ⟨n, -, h⟩ := bind_ok h; simp at h
  · obtain ⟨n, -, h⟩ := bind_ok h; simp at h
  · simp only [lift, bind_tc_ok, ok.injEq, Prod.mk.injEq] at h
    obtain ⟨-, rfl⟩ := h
    have hr' : i.val < 6 := by
      have := mt (UScalar.le_equiv _ _).2 hr; simpa using this
    have hc' : i4.val < 62 := by
      have := mt (UScalar.le_equiv _ _).2 hc
      unfold APT_CUTOFF at this; simpa using this
    refine ⟨hr', hc', rfl, fun hl => ?_⟩
    rw [hl] at hb
    simp only [core.option.Option.Insts.CoreCmpPartialEqOption.eq] at hb
    have hbt : b = true := by
      have := hb.symm
      simp at this
      exact this
    simp only [hbt, if_true] at hi
    have := UScalar.add_equiv s.run 1#u32
    rw [hi] at this
    obtain ⟨-, hv, -⟩ := this
    rw [hv]; rfl

#print axioms NonosExtraction.EntropyHealthTests.rct_cutoff
#print axioms NonosExtraction.EntropyHealthTests.alarm_resets
#print axioms NonosExtraction.EntropyHealthTests.pass_bounds

end NonosExtraction.EntropyHealthTests
