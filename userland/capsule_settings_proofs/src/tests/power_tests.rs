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

//! The Power card of the General page: the battery as the kernel reads
//! it, and in plain words what NØNOS does not do: no power profile, no
//! sleep, a lid that only darkens the screen.

use crate::settings::schema::blocks_for;
use crate::settings::schema::rows::{Live, Row, Tone};
use crate::settings::section::Section;
use crate::settings::state::power::{
    battery, battery_said, battery_value, Battery, AIRPLANE, AIRPLANE_VALUE, LID, LOW, NOTE,
    PROFILE, SLEEP, STATUS_NO_BATTERY,
};

const PRESENT: i64 = 1 << 8;
const CHARGING: i64 = 1 << 9;
const AC_ONLINE: i64 = 1 << 11;
const AC_KNOWN: i64 = 1 << 12;

#[test]
fn the_battery_reads_as_the_kernel_says() {
    assert_eq!(battery(STATUS_NO_BATTERY), Battery::None);
    assert_eq!(battery(-5), Battery::Unreadable);
    assert_eq!(battery(57), Battery::None, "a word without the present bit");
    assert_eq!(battery(PRESENT | 57), Battery::Percent(57));
    assert_eq!(battery(PRESENT | CHARGING | 80), Battery::Charging(80));
    assert_eq!(battery(PRESENT | 100), Battery::Percent(100));
    assert_eq!(battery(PRESENT | 101), Battery::Unreadable, "never a charge past 100");
    assert_eq!(battery(PRESENT | 0xFF), Battery::Unreadable);
}

#[test]
fn the_battery_row_says_it_plainly() {
    assert_eq!(battery_said(Battery::None), (None, "No battery", Tone::Idle));
    assert_eq!(battery_said(Battery::Percent(57)), (Some(57), "%", Tone::Ok));
    assert_eq!(battery_said(Battery::Charging(80)), (Some(80), "%, charging", Tone::Ok));
    assert_eq!(battery_said(Battery::Unreadable).2, Tone::Warn);
    assert_eq!(battery_said(Battery::Unasked).1, "--");
}

#[test]
fn a_battery_at_five_percent_warns_to_plug_in() {
    let low = battery(PRESENT | 5);
    assert_eq!(low, Battery::Percent(5));
    assert_eq!(battery_said(low), (Some(5), "%, low: plug in the charger", Tone::Warn));
    assert_eq!(battery_said(Battery::Percent(LOW)).2, Tone::Warn, "at the line");
    assert_eq!(battery_said(Battery::Percent(LOW + 1)), (Some(LOW + 1), "%", Tone::Ok));
    assert_eq!(battery_said(Battery::Percent(0)).1, "%, low: plug in the charger");
}

#[test]
fn a_low_battery_on_the_charger_says_it_charges() {
    let charging = battery(PRESENT | CHARGING | 5);
    assert_eq!(charging, Battery::Charging(5));
    assert_eq!(battery_said(charging), (Some(5), "%, charging", Tone::Ok));
}

#[test]
fn a_full_battery_says_full_even_with_the_charging_bit() {
    let full = battery(PRESENT | CHARGING | 100);
    assert_eq!(battery_said(full), (Some(100), "%, full", Tone::Ok));
    assert_eq!(battery_said(Battery::Percent(100)), (Some(100), "%", Tone::Ok), "off the charger");
}

#[test]
fn a_battery_on_the_charger_that_does_not_charge_says_so_and_never_warns() {
    let held = battery(PRESENT | AC_KNOWN | AC_ONLINE | 5);
    assert_eq!(held, Battery::PluggedIn(5));
    assert_eq!(battery_said(held), (Some(5), "%, plugged in, not charging", Tone::Ok));
    let full = battery(PRESENT | AC_KNOWN | AC_ONLINE | 100);
    assert_eq!(battery_said(full), (Some(100), "%, full", Tone::Ok));
}

#[test]
fn the_ac_bit_counts_only_when_the_adapter_was_read() {
    assert_eq!(battery(PRESENT | AC_ONLINE | 5), Battery::Percent(5), "AC not known");
    assert_eq!(battery(PRESENT | AC_KNOWN | 5), Battery::Percent(5), "known, off the charger");
    assert_eq!(battery_said(battery(PRESENT | AC_KNOWN | 5)).2, Tone::Warn);
    let charging = battery(PRESENT | CHARGING | AC_KNOWN | AC_ONLINE | 40);
    assert_eq!(charging, Battery::Charging(40), "the charging bit wins");
    assert_eq!(battery(AC_KNOWN | AC_ONLINE | 0xFF), Battery::None, "no battery, on AC");
}

#[test]
fn every_battery_line_fits_the_row() {
    for p in 0..=100u8 {
        for b in [Battery::Percent(p), Battery::Charging(p), Battery::PluggedIn(p)] {
            let (n, words, _) = battery_said(b);
            assert!(n.map_or(0, |_| 3) + words.len() <= 72, "{b:?}: {words}");
        }
    }
}

/// The card's rows hold short values, and its note, which wraps, says in
/// sentences what they mean; the serial lines keep the whole words.
#[test]
fn the_page_says_what_nonos_does_not_do() {
    assert_eq!((PROFILE, SLEEP, AIRPLANE_VALUE, LID), ("None", "Never", "None", "Screen off"));
    assert_eq!(AIRPLANE, "None: Wi-Fi has its own switch; Bluetooth has none");
    for said in [
        "never sleeps",
        "no power profiles",
        "Closing the lid only turns the screen off",
        "the computer keeps running",
        "no airplane mode",
        "Wi-Fi has its own switch",
    ] {
        assert!(NOTE.contains(said), "{said}");
    }
    for words in [NOTE, AIRPLANE, battery_said(Battery::Unreadable).1] {
        assert!(!words.contains("yet") && !words.contains("later"), "{words}");
        assert!(!words.contains("  "), "one space between words: {words}");
    }
}

/// The card's battery value: the charge and at most two words, each state
/// apart, the warning only off the charger and at or under `LOW`.
#[test]
fn the_card_says_the_battery_in_a_few_words() {
    assert_eq!(battery_value(Battery::Percent(3)), (Some(3), "%, plug in", Tone::Warn));
    assert_eq!(battery_value(Battery::Percent(LOW + 1)), (Some(LOW + 1), "%", Tone::Ok));
    assert_eq!(battery_value(Battery::Charging(3)), (Some(3), "%, charging", Tone::Ok));
    assert_eq!(battery_value(Battery::PluggedIn(3)), (Some(3), "%, not charging", Tone::Ok));
    assert_eq!(battery_value(Battery::PluggedIn(100)).1, "%, full");
    assert_eq!(battery_value(Battery::Unreadable), (None, "Cannot be read", Tone::Warn));
    for p in 0..=100u8 {
        for b in [Battery::Percent(p), Battery::Charging(p), Battery::PluggedIn(p)] {
            assert_eq!(battery_value(b).2, battery_said(b).2, "{b:?}: one tone, card and serial");
        }
    }
}

#[test]
fn the_general_page_shows_the_power_card_and_its_five_rows() {
    let card = blocks_for(Section::General).iter().find(|b| b.title == "Power");
    let rows: Vec<Live> = card
        .expect("a Power card on General")
        .rows
        .iter()
        .filter_map(|r| match r {
            Row::Live(_, l) => Some(*l),
            _ => None,
        })
        .collect();
    assert!(matches!(
        rows[..],
        [Live::Battery, Live::PowerProfile, Live::Sleep, Live::Airplane, Live::Lid]
    ));
}

#[test]
fn opening_general_reads_the_battery_and_says_it_on_serial() {
    let src = include_str!("../../../capsule_settings/src/settings/state/set_section.rs");
    let arm = "if matches!(section, Section::General | Section::Wifi | Section::Bluetooth) {";
    let at = src.find(arm).expect("the arm that reads the battery");
    let read = src[at..].find("power::battery(nonos_libc::mk_battery_state())").expect("reads");
    let general = src[at..].find("if section == Section::General {").expect("General alone says");
    let said = src[at..].find("power_say::say(state.battery)").expect("says");
    assert!(read < general && general < said);
    let say = include_str!("../../../capsule_settings/src/settings/state/power_say.rs");
    assert!(say.contains("Line::new(b\"SETTINGS\").text(b\"Power: battery \")"));
    assert!(say.contains("battery_said(b)"), "the card's own words");
    assert!(
        say.contains("text(b\"Power: airplane mode \")") && say.contains("AIRPLANE.as_bytes()")
    );
}

/// A dying battery off the charger: every reading down to empty says the
/// charge and one calm instruction, and a reading that stops says so
/// without a number. No row shouts, and none is cut on a Settings row.
#[test]
fn a_dying_battery_reads_calmly_down_to_empty() {
    for p in [3, 1, 0] {
        assert_eq!(
            battery_said(battery(PRESENT | i64::from(p))),
            (Some(p), "%, low: plug in the charger", Tone::Warn)
        );
    }
    let stopped = battery(-62);
    assert_eq!(battery_said(stopped), (None, "A battery whose charge cannot be read", Tone::Warn));
    assert_eq!(battery_said(battery(PRESENT | 0xFF)).0, None, "no number the kernel did not give");
    for rc in [PRESENT | 3, PRESENT | 1, PRESENT, -62, PRESENT | 0xFF] {
        let words = battery_said(battery(rc)).1;
        assert!(!words.contains('!') && !words.to_lowercase().contains("critical"), "{words}");
        assert!(words.len() + 3 <= 72, "{words}");
    }
}

/// The General page left open follows the battery down: each tick reads
/// it again, and only a reading that differs repaints and is said.
#[test]
fn the_open_page_follows_a_battery_running_down() {
    use crate::tick_view::reread;
    struct Page {
        battery: Battery,
        kernel: Vec<i64>,
    }
    let mut page = Page {
        battery: battery(PRESENT | 5),
        kernel: vec![-62, PRESENT | 1, PRESENT | 3, PRESENT | 3],
    };
    let mut said = Vec::new();
    while !page.kernel.is_empty() {
        let changed =
            reread(&mut page, |p| p.battery, |p| p.battery = battery(p.kernel.pop().unwrap()));
        if changed {
            said.push(battery_said(page.battery).0);
        }
    }
    assert_eq!(said, [Some(3), Some(1), None], "5 to 3 to 1, then the reading stops");
    let tick = include_str!("../../../capsule_settings/src/settings/page_tick.rs");
    let general = tick.split("Section::General =>").nth(1).expect("the General page's arm");
    let general = general.split("Section::Security").next().unwrap();
    assert!(general.contains("reread(state, |s| s.battery, |s| s.battery = battery_now())"));
    assert!(general.contains("if changed {") && general.contains("say_battery(state.battery)"));
    assert!(tick.contains("super::state::power::battery(nonos_libc::mk_battery_state())"));
}
