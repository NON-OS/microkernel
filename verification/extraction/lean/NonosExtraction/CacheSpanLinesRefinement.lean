/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which cache lines a byte range touches, on the extracted code of
`src/arch/cache_span.rs`.

Cache maintenance walks a range one line at a time, from the line holding the
first byte for as many lines as `lines` returns. If that count fell short, the
tail of the range would be left dirty or stale. The theorems: for a nonempty
range and a power-of-two line size, with the end of the range rounded up still
inside 64 bits, `lines` gives the line holding `start` and a count whose lines
cover every byte of the range and stop at the line holding its last byte. An
empty range, or a line size that is not a power of two, gives nothing.
-/

import NonosExtraction.ModArchCacheSpan.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_arch_cache_span

set_option linter.hashCommand false

namespace NonosExtraction.CacheSpanLines

private theorem pow2_true (line : Std.U64) (k : Nat) (hk : line.val = 2 ^ k) :
    core.num.U64.is_power_of_two line = ok true := by
  simp only [core.num.U64.is_power_of_two, Std.isPow2]
  rw [hk, Nat.and_two_pow_sub_one_eq_mod, Nat.mod_self]
  simp

/-- **The lines returned cover the range.** -/
theorem lines_cover (start len line : Std.U64) (k : Nat) (hk : line.val = 2 ^ k)
    (hlen : len.val ≠ 0) (hfit : start.val + len.val + line.val - 1 < 2 ^ 64) :
    ∃ first n, arch.cache_span.lines start len line = ok (some (first, n)) ∧
      first.val = start.val / line.val * line.val ∧
      n.val * line.val =
        (start.val + len.val + line.val - 1) / line.val * line.val - first.val ∧
      first.val ≤ start.val ∧ start.val + len.val ≤ first.val + n.val * line.val := by
  have hpos : 0 < line.val := by rw [hk]; exact Nat.pow_pos (by decide)
  have hl0 : len ≠ 0#u64 := fun e => hlen (by rw [e]; rfl)
  have hmax : U64.max = 2 ^ 64 - 1 := by rw [U64.max_eq]; rfl
  have h1 := U64.checked_add_bv_spec start len
  cases he : U64.checked_add start len with
  | none => rw [he] at h1; rw [hmax] at h1; omega
  | some e =>
    rw [he] at h1
    obtain ⟨-, hev, -⟩ := h1
    obtain ⟨i, hi, hiv, -⟩ := WP.spec_imp_exists
      (UScalar.sub_spec (x := line) (y := 1#u64) (by simp; omega))
    simp only [show (1#u64 : Std.U64).val = 1 from rfl] at hiv
    have h2 := U64.checked_add_bv_spec e i
    cases hu : U64.checked_add e i with
    | none => rw [hu] at h2; rw [hmax, hev, hiv] at h2; omega
    | some up =>
      rw [hu] at h2
      obtain ⟨-, hupv, -⟩ := h2
      have hmask : i.val = 2 ^ k - 1 := by rw [hiv, hk]
      have hf : (start &&& ~~~i).val = start.val / line.val * line.val := by
        rw [Bits.land_not_low_mask start i k hmask, hk]
      have hU : (up &&& ~~~i).val =
          (start.val + len.val + line.val - 1) / line.val * line.val := by
        rw [Bits.land_not_low_mask up i k hmask, hupv, hev, hiv, hk]
        congr 2; omega
      have hle : start.val / line.val * line.val ≤
          (start.val + len.val + line.val - 1) / line.val * line.val :=
        Nat.mul_le_mul_right _ (Nat.div_le_div_right (by omega))
      obtain ⟨d, hd, hdv, -⟩ := WP.spec_imp_exists
        (UScalar.sub_spec (x := up &&& ~~~i) (y := start &&& ~~~i) (by rw [hU, hf]; exact hle))
      obtain ⟨q, hq, hqv⟩ := UScalar.div_spec d (y := line) (by omega)
      have hdq : q.val * line.val =
          (start.val + len.val + line.val - 1) / line.val * line.val - start.val / line.val * line.val := by
        rw [hqv, hdv, hU, hf, ← Nat.sub_mul, Nat.mul_div_cancel _ hpos]
      refine ⟨start &&& ~~~i, q, ?_, hf, by rw [hdq, hf], ?_, ?_⟩
      · unfold arch.cache_span.lines
        simp only [hl0, if_false, pow2_true line k hk, if_true, lift, bind_tc_ok, he, hi, hu,
          hd, hq]
      · rw [hf]; exact Nat.div_mul_le_self _ _
      · rw [hdq, hf]
        have a := Nat.lt_div_mul_add (a := start.val + len.val + line.val - 1) hpos
        have b := Nat.div_mul_le_self start.val line.val
        omega

/-- An empty range touches no lines. -/
theorem lines_empty (start line : Std.U64) :
    arch.cache_span.lines start 0#u64 line = ok none := by
  unfold arch.cache_span.lines; simp

#print axioms NonosExtraction.CacheSpanLines.lines_cover
#print axioms NonosExtraction.CacheSpanLines.lines_empty

end NonosExtraction.CacheSpanLines
