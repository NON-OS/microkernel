// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! What MkBatteryStatus believes: nothing before a report or once it is
//! three minutes old; a percentage, absent or present-unknown otherwise.
//! One test, since the report is one static the cases would share.

use super::power_report::{
    battery, record, state, Battery, BATTERY_PRESENT, CHARGING, DISCHARGING, KNOWN_BITS,
    PERCENT_MASK,
};

/// The minutes left, as the ACPI service lays them in the word
/// (capsule_acpi/src/power/word.rs): bits 16-31 under bit 13.
const MINUTES_KNOWN: u64 = 1 << 13;
const MINUTES_SHIFT: u32 = 16;
const MINUTES_MASK: u64 = 0xFFFF << MINUTES_SHIFT;
/// A battery gave a value no battery has (capsule_acpi power/word.rs).
const IMPOSSIBLE: u64 = 1 << 14;
/// A thermal zone at or past a mark, and its degrees in bits 32-39
/// (capsule_acpi power/heat.rs).
const HOT: u64 = 1 << 15;
const DEGREES_SHIFT: u32 = 32;

const BATTERY: &str = include_str!("../../../../src/syscall/microkernel/battery.rs");
const LIBC: &str = include_str!("../../../libc/src/battery.rs");

/// MkBatteryStatus's forms: 0 the percentage, 1 the word, others EINVAL;
/// libc's state call asks for form 1 in the first register.
#[test]
fn the_forms_are_the_ones_libc_asks_for() {
    let flat = |s: &str| s.split_whitespace().collect::<String>();
    let arms = "FORM_PERCENT=>report::answer(),FORM_STATE=>report::state(),_=>returnERRNO_INVAL,";
    assert!(flat(BATTERY).contains(arms), "each form to its answer");
    assert!(flat(BATTERY).contains("pubconstFORM_STATE:u64=1;"));
    assert!(flat(LIBC).contains("call_raw(N_MK_BATTERY_STATUS,[1,0,0,0,0,0])"));
    assert!(flat(LIBC).contains("call_raw(N_MK_BATTERY_STATUS,[0;6])"), "form 0 as before");
}

#[test]
fn reports_are_believed_while_fresh() {
    assert_eq!((battery(1_000), state(1_000)), (Battery::Unreported, None), "nothing yet");
    assert_eq!(record(BATTERY_PRESENT | CHARGING | 57, 10_000), None, "the first report");
    assert_eq!(battery(10_000), Battery::Percent(57));
    assert_eq!(battery(190_000), Battery::Percent(57), "exactly three minutes");
    // MkBatteryStatus form 1: the whole word, as long as the percentage.
    assert_eq!(state(190_000), Some(BATTERY_PRESENT | CHARGING | 57));
    assert_eq!((battery(190_001), state(190_001)), (Battery::Unreported, None), "stale");
    // The word replaced, for the bring-up trace's "battery came or went".
    assert_eq!(record(0, 200_000), Some(BATTERY_PRESENT | CHARGING | 57));
    assert_eq!(battery(200_500), Battery::Absent);
    record(BATTERY_PRESENT | PERCENT_MASK, 300_000);
    assert_eq!(battery(300_000), Battery::Present, "present, charge unknown");
    record(BATTERY_PRESENT | 101, 400_000);
    assert_eq!(battery(400_000), Battery::Present, "a charge above 100 is not believed");
    record(BATTERY_PRESENT, 0);
    assert_eq!(
        battery(1),
        Battery::Percent(0),
        "a report at boot's first millisecond still counts"
    );
    // The minutes left ride in bits 16-31 with their own known bit, and the
    // state form hands them on whole.
    let left = BATTERY_PRESENT | DISCHARGING | MINUTES_KNOWN | (135 << MINUTES_SHIFT) | 57;
    record(left, 500_000);
    assert_eq!(state(500_000), Some(left));
    assert_eq!((state(500_000).unwrap() & MINUTES_MASK) >> MINUTES_SHIFT, 135);
    assert_eq!(battery(500_000), Battery::Percent(57), "the minutes leave the charge as it is");
    // A value no battery has: the charge is unknown and the bit rides on.
    let odd = BATTERY_PRESENT | DISCHARGING | IMPOSSIBLE | PERCENT_MASK;
    record(odd, 600_000);
    assert_eq!(state(600_000), Some(odd));
    assert_eq!(battery(600_000), Battery::Present, "an impossible value is no charge");
    // The heat rides on the word and leaves the charge as it is.
    let hot = 57 | BATTERY_PRESENT | DISCHARGING | HOT | (92 << DEGREES_SHIFT);
    record(hot, 700_000);
    assert_eq!(state(700_000), Some(hot));
    assert_eq!(battery(700_000), Battery::Percent(57), "the heat leaves the charge as it is");
    // On a machine with no battery too.
    record(HOT | (92 << DEGREES_SHIFT), 800_000);
    assert_eq!(battery(800_000), Battery::Absent);
    assert_eq!(state(800_000), Some(HOT | (92 << DEGREES_SHIFT)));
}

/// MkAcpiPower takes the known bits and nothing else: the charge, the
/// flags, the minutes' known bit, the impossible bit, the minutes, the hot
/// bit and the degrees; bit 40 up is refused.
#[test]
fn the_word_knows_the_minutes_the_heat_and_nothing_past_them() {
    assert_eq!(MINUTES_MASK, 0xFFFF_0000);
    assert_eq!(KNOWN_BITS, 0xFF_FFFF_FFFF);
    assert_ne!(KNOWN_BITS & IMPOSSIBLE, 0);
    assert_ne!(KNOWN_BITS & HOT, 0);
    assert_eq!(KNOWN_BITS & (0xFF << DEGREES_SHIFT), 0xFF << DEGREES_SHIFT);
    for bit in [40, 41, 48, 63] {
        assert_eq!(KNOWN_BITS & (1 << bit), 0, "bit {bit}");
    }
}

/// MkAcpiPower refuses a word with any bit past the known ones before it
/// keeps anything: the check comes first in the call, answers EINVAL, and
/// nothing is recorded on that path (src/syscall/microkernel/acpi/power.rs,
/// which reaches the clock and the trace and so is held by its text).
#[test]
fn mk_acpi_power_refuses_unknown_bits_before_it_records() {
    const CALL: &str = include_str!("../../../../src/syscall/microkernel/acpi/power.rs");
    let body = &CALL[CALL.find("pub fn sys_acpi_power(").expect("the call")..];
    let check = body.find("if report & !KNOWN_BITS != 0 {").expect("the known bits are checked");
    let refused = &body[check..check + body[check..].find('}').expect("its end")];
    assert!(refused.contains("return ERRNO_INVAL;"), "{refused}");
    let kept = body.find("record(report,").expect("the word is kept");
    assert!(check < kept, "checked before it is kept");
}
