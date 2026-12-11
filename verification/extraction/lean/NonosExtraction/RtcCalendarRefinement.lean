/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The calendar of the RTC, on the extracted code of
`src/arch/x86_64/time/rtc/calendar.rs`.

- `is_leap_year` is the Gregorian rule: divisible by 4 and not by 100, or by
  400.
- `days_in_month` gives 31, 30, or 28 and 29 for February by that rule, for
  months 1 to 12, and 0 for anything else; so a valid month has 28 to 31 days.
Neither fails.
-/

import NonosExtraction.X8664TimeRtcUnix

open Aeneas Aeneas.Std Result
open nonos_x_x86_64_time_rtc_unix

set_option linter.hashCommand false

namespace NonosExtraction.RtcCalendar

/-- The Gregorian leap-year rule. -/
def Leap (y : Nat) : Prop := (y % 4 = 0 ∧ y % 100 ≠ 0) ∨ y % 400 = 0

instance (y : Nat) : Decidable (Leap y) := by unfold Leap; infer_instance

/-- The days of month `m`, 0 for a month that is not one. -/
def monthDays (leap : Bool) (m : Nat) : Nat :=
  if m = 2 then (if leap then 29 else 28)
  else if m = 1 ∨ m = 3 ∨ m = 5 ∨ m = 7 ∨ m = 8 ∨ m = 10 ∨ m = 12 then 31
  else if m = 4 ∨ m = 6 ∨ m = 9 ∨ m = 11 then 30
  else 0

private theorem rem_val (x y : Std.U16) (hy : y.val ≠ 0) :
    ∃ z, x % y = ok z ∧ z.val = x.val % y.val :=
  WP.spec_imp_exists (UScalar.rem_spec x hy)

private theorem eq0 (z : Std.U16) : (z = 0#u16) ↔ z.val = 0 :=
  ⟨fun h => by rw [h]; rfl, fun h => UScalar.eq_of_val_eq (by rw [h]; rfl)⟩

/-- **The Gregorian rule.** -/
theorem is_leap_year_is_gregorian (year : Std.U16) :
    arch.x86_64.time.rtc.calendar.is_leap_year year = ok (decide (Leap year.val)) := by
  obtain ⟨a, ha, hav⟩ := rem_val year 4#u16 (by decide)
  obtain ⟨b, hb, hbv⟩ := rem_val year 100#u16 (by decide)
  obtain ⟨c, hc, hcv⟩ := rem_val year 400#u16 (by decide)
  simp only [show (4#u16 : Std.U16).val = 4 from rfl, show (100#u16 : Std.U16).val = 100 from rfl,
    show (400#u16 : Std.U16).val = 400 from rfl] at hav hbv hcv
  unfold arch.x86_64.time.rtc.calendar.is_leap_year
  simp only [ha, hb, hc, bind_tc_ok, eq0, hav, hbv, hcv, bne_iff_ne, ne_eq, Leap]
  by_cases h4 : year.val % 4 = 0 <;> by_cases h1 : year.val % 100 = 0 <;>
    by_cases h400 : year.val % 400 = 0 <;> simp [h4, h1, h400]

private theorem ne_val {x y : Std.U8} (h : x = y → False) : x.val ≠ y.val :=
  fun e => h (UScalar.eq_of_val_eq e)

/-- **Days in a month.** -/
theorem days_in_month_is_the_calendar (year : Std.U16) (month : Std.U8) :
    ∃ r, arch.x86_64.time.rtc.calendar.days_in_month year month = ok r ∧
      r.val = monthDays (decide (Leap year.val)) month.val := by
  unfold arch.x86_64.time.rtc.calendar.days_in_month
  split
  all_goals (first | exact ⟨_, rfl, rfl⟩ | skip)
  · rw [is_leap_year_is_gregorian]
    simp only [bind_tc_ok]
    by_cases hl : Leap year.val
    · refine ⟨29#u8, by simp [hl], ?_⟩
      unfold monthDays; split
      · simp [hl]; try rfl
      · rename_i h; exact absurd rfl h
    · refine ⟨28#u8, by simp [hl], ?_⟩
      unfold monthDays; split
      · simp [hl]; try rfl
      · rename_i h; exact absurd rfl h
  · rename_i n1 n2 n3 n4 n5 n6 n7 n8 n9 n10 n11 n12
    have v1 := ne_val n1; have v2 := ne_val n2; have v3 := ne_val n3; have v4 := ne_val n4
    have v5 := ne_val n5; have v6 := ne_val n6; have v7 := ne_val n7; have v8 := ne_val n8
    have v9 := ne_val n9; have v10 := ne_val n10; have v11 := ne_val n11
    have v12 := ne_val n12
    change month.val ≠ 1 at v1; change month.val ≠ 3 at v2; change month.val ≠ 5 at v3
    change month.val ≠ 7 at v4; change month.val ≠ 8 at v5; change month.val ≠ 10 at v6
    change month.val ≠ 12 at v7; change month.val ≠ 4 at v8; change month.val ≠ 6 at v9
    change month.val ≠ 9 at v10; change month.val ≠ 11 at v11; change month.val ≠ 2 at v12
    refine ⟨0#u8, rfl, ?_⟩
    simp only [monthDays]
    rw [if_neg v12, if_neg (by omega), if_neg (by omega)]; rfl

/-- A month from 1 to 12 has 28 to 31 days. -/
theorem valid_month_days (year : Std.U16) (month : Std.U8) (h1 : 1 ≤ month.val)
    (h12 : month.val ≤ 12) :
    ∃ r, arch.x86_64.time.rtc.calendar.days_in_month year month = ok r ∧
      28 ≤ r.val ∧ r.val ≤ 31 := by
  obtain ⟨r, hr, hv⟩ := days_in_month_is_the_calendar year month
  refine ⟨r, hr, ?_⟩
  rw [hv]; unfold monthDays
  split
  · split <;> omega
  · split
    · omega
    · split
      · omega
      · omega

#print axioms NonosExtraction.RtcCalendar.is_leap_year_is_gregorian
#print axioms NonosExtraction.RtcCalendar.days_in_month_is_the_calendar
#print axioms NonosExtraction.RtcCalendar.valid_month_days

end NonosExtraction.RtcCalendar
