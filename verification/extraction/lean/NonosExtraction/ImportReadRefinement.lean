/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The direct reads of Tide, on the extracted code (docs/kernel/tide-direct-read.md).

`import_read_rule::plan` decides a direct read before anything is pinned or
lent: from the extent of the import and what the caller asks, the sectors the
drive reads and the pages the kernel lends it. Nothing past what it returns is
read or lent, so its promise is the bounds of the read, and the extent and the ask
come from an untrusted plan and an untrusted caller.

`every_sector_read_lies_in_the_extent`: each sector the drive is told to read
holds a byte of the import, and its number does not wrap.
`every_byte_written_lies_in_the_buffer`: each byte the drive writes is inside
the buffer of the caller, below the top of the address space, and inside the pages
lent, which are no more than the ceiling. Both are read off `plan_ok`, which
states what an answer means: the range inside the extent, the offset whole
sectors, the buffer page-aligned, the sectors the fewest that cover the range.

`admit_ok` and `admit_surface_ok` are the two halves of the lend rule: a lend is
made only to a drive a driver holds and a remapping unit confines, and only
of a surface the reader holds attached and may write, for a read of one to
LEND_PAGES_MAX pages its surface covers; `only_the_read_s_pages_are_lent`
says the lend carries those pages and no more; `a_read_only_share_lends_nothing` names the refusal a
receiver of a read-only share gets.

The two library calls the rules make, `u64::div_ceil` and `Option::ok_or`,
are defined in `ImportRead/FunsExternal.lean` as their documented behaviour,
not left as axioms; `div_ceil_val` is what the first computes.
-/

import ImportRead.Funs

open Aeneas Aeneas.Std Result
open nonos_import_read

namespace NonosExtraction.ImportReadRefinement

theorem div_ceil_val (a b : Std.U64) (hb : b.val ≠ 0) :
    ∃ q : Std.U64, core.num.U64.div_ceil a b = ok q ∧
      q.val = a.val / b.val + (if a.val % b.val = 0 then 0 else 1) := by
  unfold core.num.U64.div_ceil
  have hd := U64.div_spec a hb
  have hm := U64.rem_spec a hb
  cases hq : a / b with
  | fail e => rw [hq] at hd; simp at hd
  | div => rw [hq] at hd; simp at hd
  | ok q =>
    rw [hq] at hd; simp only [WP.spec_ok] at hd
    cases hr : a % b with
    | fail e => rw [hr] at hm; simp at hm
    | div => rw [hr] at hm; simp at hm
    | ok r =>
      rw [hr] at hm; simp only [WP.spec_ok] at hm
      by_cases h0 : r = 0#u64
      · have hr0 : r.val = 0 := by rw [h0]; rfl
        refine ⟨q, by simp [h0], ?_⟩
        rw [hd, ← hm, hr0]; simp
      · have hr0 : r.val ≠ 0 := fun h => h0 (by apply UScalar.eq_of_val_eq; simpa using h)
        have hb2 : 2 ≤ b.val := by
          rcases Nat.lt_or_ge b.val 2 with h | h
          · have h1 : b.val = 1 := by omega
            rw [hm, h1, Nat.mod_one] at hr0; exact absurd rfl hr0
          · exact h
        have hq2 : q.val + (1#u64).val ≤ U64.max := by
          have := a.hBounds; rw [hd]
          have : a.val / b.val ≤ a.val / 2 := Nat.div_le_div_left hb2 (by decide)
          simp [U64.max, U64.numBits] at *; omega
        have hadd := U64.add_spec hq2
        cases hs : q + 1#u64 with
        | fail e => rw [hs] at hadd; simp at hadd
        | div => rw [hs] at hadd; simp at hadd
        | ok s =>
          rw [hs] at hadd; simp only [WP.spec_ok] at hadd
          refine ⟨s, by simp [h0, hs], ?_⟩
          rw [hadd, hd, ← hm]; simp [hr0]

theorem sector_val : import_read_rule.SECTOR.val = 512 := by simp [import_read_rule.SECTOR]
theorem page_val : import_read_rule.PAGE.val = 4096 := by simp [import_read_rule.PAGE]

set_option maxHeartbeats 2000000 in
/-- What `plan` promises when it answers a read: the facts the two theorems
    below are read from. -/
theorem plan_ok (e : import_read_rule.Extent) (a : import_read_rule.Ask) (c : Std.U64)
    (r : import_read_rule.Read)
    (h : import_read_rule.plan e a c = ok (.Ok r)) :
    0 < a.len.val ∧ a.offset.val + a.len.val ≤ e.bytes.val ∧ a.offset.val % 512 = 0 ∧
      a.buf.val % 4096 = 0 ∧ r.lba.val = e.lba.val + a.offset.val / 512 ∧
      a.len.val ≤ r.sectors.val * 512 ∧ r.sectors.val * 512 < a.len.val + 512 ∧
      r.sectors.val * 512 ≤ a.buf_len.val ∧ a.buf.val + r.sectors.val * 512 ≤ U64.max ∧
      r.sectors.val * 512 ≤ r.pages.val * 4096 ∧ r.pages.val ≤ c.val ∧
      r.lba.val + r.sectors.val ≤ U64.max := by
  unfold import_read_rule.plan at h
  by_cases h0 : a.len = 0#u64
  · simp [h0] at h
  rw [if_neg h0] at h
  have hs := U64.checked_add_bv_spec a.offset a.len
  cases ho : U64.checked_add a.offset a.len with
  | none => simp [ho, lift, core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual] at h
  | some s =>
    simp only [ho] at hs
    simp only [ho, lift, core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      bind_tc_ok, core.num.U64.is_multiple_of, UScalar.is_multiple_of] at h
    obtain ⟨q, hdc, hq⟩ := div_ceil_val a.len import_read_rule.SECTOR (by simp [sector_val])
    rw [hdc] at h
    simp only [bind_tc_ok] at h
    have hmw := UScalar.mul_equiv q import_read_rule.SECTOR
    have hmq : q * import_read_rule.SECTOR = UScalar.mul q import_read_rule.SECTOR := rfl
    rw [← hmq] at hmw
    cases hw : q * import_read_rule.SECTOR with
    | fail _ => simp only [hw, bind_tc_fail] at h; split_ifs at h <;> simp at h
    | div => simp only [hw, bind_tc_div] at h; split_ifs at h <;> simp at h
    | ok w =>
      rw [hw] at hmw
      simp only [hw, bind_tc_ok] at h
      have hb := U64.checked_add_bv_spec a.buf w
      cases hbw : U64.checked_add a.buf w with
      | none => simp only [hbw, core.option.Option.is_none] at h; split_ifs at h <;> simp_all
      | some bw =>
        simp only [hbw] at hb
        simp only [hbw, core.option.Option.is_none] at h
        obtain ⟨p, hdp, hp⟩ := div_ceil_val w import_read_rule.PAGE (by simp [page_val])
        rw [hdp] at h
        simp only [bind_tc_ok] at h
        have hdo := U64.div_spec a.offset (y := import_read_rule.SECTOR) (by simp [sector_val])
        cases hi : a.offset / import_read_rule.SECTOR with
        | fail _ => rw [hi] at hdo; simp at hdo
        | div => rw [hi] at hdo; simp at hdo
        | ok i =>
          rw [hi] at hdo; simp only [WP.spec_ok] at hdo
          simp only [hi, bind_tc_ok] at h
          have hl := U64.checked_add_bv_spec e.lba i
          cases hli : U64.checked_add e.lba i with
          | none =>
            simp only [hli, bind_tc_ok,
              core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual] at h
            repeat' (split at h)
            all_goals (injection h with h; cases h)
          | some l =>
            simp only [hli] at hl
            simp only [hli, bind_tc_ok] at h
            have he := U64.checked_add_bv_spec l q
            cases hlq : U64.checked_add l q with
            | none =>
              simp only [hlq, bind_tc_ok,
                core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual] at h
              repeat' (split at h)
              all_goals (injection h with h; cases h)
            | some _ =>
              simp only [hlq] at he
              simp only [hlq, bind_tc_ok] at h
              repeat' (split at h)
              all_goals (try (injection h with h; cases h; done))
              all_goals
                injection h with h; injection h with h; subst h
                simp only [sector_val, page_val, beq_iff_eq, gt_iff_lt, not_lt, Bool.not_eq_true,
                  Option.isNone_some] at *
                have h512 := Nat.div_add_mod a.len.val 512
                have h4096 := Nat.div_add_mod w.val 4096
                have ho512 := Nat.div_add_mod a.offset.val 512
                have hl512 := Nat.mod_lt a.len.val (show 512 > 0 by decide)
                have hw4096 := Nat.mod_lt w.val (show 4096 > 0 by decide)
                split at hq <;> split at hp <;> simp_all <;> omega


set_option maxRecDepth 8192 in
/-- Each sector the drive reads holds a byte of the import, and the sector
    numbers do not wrap. -/
theorem every_sector_read_lies_in_the_extent (e : import_read_rule.Extent)
    (a : import_read_rule.Ask) (c : Std.U64) (r : import_read_rule.Read)
    (h : import_read_rule.plan e a c = ok (.Ok r)) :
    ∀ k, k < r.sectors.val →
      e.lba.val ≤ r.lba.val + k ∧ (r.lba.val + k - e.lba.val) * 512 < e.bytes.val ∧
        r.lba.val + k ≤ U64.max := by
  obtain ⟨hl, hx, ho, -, hlba, -, hs, -, -, -, -, hw⟩ := plan_ok e a c r h
  clear h
  intro k hk
  have hd := Nat.div_add_mod a.offset.val 512
  generalize U64.max = M at *
  rw [hlba]
  refine ⟨by omega, ?_, by omega⟩
  have : (e.lba.val + a.offset.val / 512 + k - e.lba.val) = a.offset.val / 512 + k := by omega
  rw [this]
  omega

set_option maxRecDepth 8192 in
/-- Each byte the drive writes lies in the buffer of the caller, below the top of
    the address space, and in the pages lent, which are within the ceiling. -/
theorem every_byte_written_lies_in_the_buffer (e : import_read_rule.Extent)
    (a : import_read_rule.Ask) (c : Std.U64) (r : import_read_rule.Read)
    (h : import_read_rule.plan e a c = ok (.Ok r)) :
    (∀ i, i < r.sectors.val * 512 →
      i < a.buf_len.val ∧ a.buf.val + i ≤ U64.max ∧ i < r.pages.val * 4096) ∧
      r.pages.val ≤ c.val := by
  obtain ⟨-, -, -, -, -, -, -, hb, hm, hp, hc, -⟩ := plan_ok e a c r h
  clear h
  generalize U64.max = M at *
  exact ⟨fun i hi => ⟨by omega, by omega, by omega⟩, hc⟩

/-- A lend is made only to a drive a driver holds and an IOMMU confines. -/
theorem admit_ok (held iommu : Bool) :
    lend_rule.admit held iommu = ok (.Ok ()) ↔ held = true ∧ iommu = true := by
  cases held <;> cases iommu <;> simp [lend_rule.admit]

/-- A lend is made only of a surface the reader holds attached and may
    write, for a read of one page up to the ceiling that the surface
    pages cover. -/
theorem admit_surface_ok (attached writable : Bool) (held wanted : Std.Usize) :
    lend_rule.admit_surface attached writable held wanted = ok (.Ok ()) ↔
      attached = true ∧ writable = true ∧ 0 < wanted.val ∧ wanted.val ≤ 1024 ∧
        wanted.val ≤ held.val := by
  have hmax : lend_rule.LEND_PAGES_MAX.val = 1024 := by simp [lend_rule.LEND_PAGES_MAX]
  cases attached
  · simp [lend_rule.admit_surface]
  · cases writable
    · simp [lend_rule.admit_surface]
    · by_cases h0 : wanted = 0#usize
      · have : wanted.val = 0 := by rw [h0]; rfl
        simp [lend_rule.admit_surface, h0]
      · have hp : wanted.val ≠ 0 := fun h => h0 (by apply UScalar.eq_of_val_eq; simpa using h)
        by_cases h1 : wanted > lend_rule.LEND_PAGES_MAX
        · have : 1024 < wanted.val := by rw [← hmax]; exact h1
          simp [lend_rule.admit_surface, h1]; omega
        · have : wanted.val ≤ 1024 := by rw [← hmax]; exact Nat.le_of_not_lt h1
          by_cases h2 : wanted > held
          · have : held.val < wanted.val := h2
            simp [lend_rule.admit_surface, h0, h1, h2]; omega
          · have : wanted.val ≤ held.val := Nat.le_of_not_lt h2
            simp [lend_rule.admit_surface, h0, h1, h2]; omega

/-- A reader that holds a surface attached but may not write it, a
    receiver of a read-only share, is refused the lend by name. -/
theorem a_read_only_share_lends_nothing (held wanted : Std.Usize) :
    lend_rule.admit_surface true false held wanted = ok (.Err .NotWritable) := by
  simp [lend_rule.admit_surface]

/-- An admitted lend carries exactly the pages the planned read writes. -/
theorem only_the_read_s_pages_are_lent (held wanted : Std.Usize)
    (h : lend_rule.admit_surface true true held wanted = ok (.Ok ())) :
    lend_rule.lent_pages held wanted = ok wanted := by
  obtain ⟨-, -, -, -, hle⟩ := (admit_surface_ok true true held wanted).mp h
  unfold lend_rule.lent_pages core.cmp.impls.OrdUsize.min
  by_cases hl : wanted < held
  · simp [hl]
  · have : held.val ≤ wanted.val := Nat.le_of_not_lt hl
    have heq : held = wanted := by apply UScalar.eq_of_val_eq; omega
    simp [hl, heq]

/-- A lend is made to the domain of a driver only while the runs it holds from
    unanswered reads, with the pages of this lend, stay within four lends. -/
theorem admit_held_ok (held wanted : Std.Usize) :
    lend_rule.admit_held held wanted = ok (.Ok ()) ↔ held.val + wanted.val ≤ 4096 := by
  have hs := core.num.checked_add_UScalar_bv_spec held wanted
  have hm : lend_rule.HELD_PAGES_MAX = 4096#usize := by simp [lend_rule.HELD_PAGES_MAX]
  have hu : 4096 < UScalar.max UScalarTy.Usize := by scalar_tac
  unfold lend_rule.admit_held
  simp only [lift, hm, Usize.checked_add, bind_tc_ok]
  cases h : core.num.checked_add_UScalar held wanted with
  | none =>
    simp only [h] at hs
    simp only [ok.injEq, reduceCtorEq, false_iff, not_le]
    omega
  | some z =>
    simp only [h] at hs
    obtain ⟨_, hz, _⟩ := hs
    by_cases hl : z ≤ 4096#usize
    · have : z.val ≤ 4096 := hl
      simp [hl]; omega
    · have : 4096 < z.val := Nat.lt_of_not_le hl
      simp [hl]; omega

#print axioms NonosExtraction.ImportReadRefinement.div_ceil_val
#print axioms NonosExtraction.ImportReadRefinement.plan_ok
#print axioms NonosExtraction.ImportReadRefinement.every_sector_read_lies_in_the_extent
#print axioms NonosExtraction.ImportReadRefinement.every_byte_written_lies_in_the_buffer
#print axioms NonosExtraction.ImportReadRefinement.admit_ok
#print axioms NonosExtraction.ImportReadRefinement.admit_surface_ok
#print axioms NonosExtraction.ImportReadRefinement.a_read_only_share_lends_nothing
#print axioms NonosExtraction.ImportReadRefinement.only_the_read_s_pages_are_lent
#print axioms NonosExtraction.ImportReadRefinement.admit_held_ok
end NonosExtraction.ImportReadRefinement
