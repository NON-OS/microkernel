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

//! What a tooltip or a screen reader says for the bar's battery and network
//! icons: one plain line each, short enough for a tooltip, and never a
//! number the kernel did not give.

use crate::battery_text::{
    battery_low, battery_spoken, net_spoken, tip, Ac, BarIcon, Battery, TimeLeft, LOW_PERCENT,
    NET_OFFLINE, NET_ONLINE, SPOKEN_MAX,
};

/// The report word's bits (`src/hardware/broker/acpi/power_report.rs`).
const PRESENT: i64 = 1 << 8;
const CHARGING: i64 = 1 << 9;
const AC_ONLINE: i64 = 1 << 11;
const AC_KNOWN: i64 = 1 << 12;

fn said(b: Battery, ac: Ac) -> String {
    let mut buf = [0u8; SPOKEN_MAX];
    let n = battery_spoken(b, ac, TimeLeft::Idle, &mut buf);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

fn every() -> Vec<(Battery, Ac)> {
    let mut all = Vec::new();
    for ac in [Ac::Online, Ac::Offline, Ac::Unknown] {
        all.push((Battery::None, ac));
        all.push((Battery::Unavailable, ac));
        for p in 0..=120 {
            all.push((Battery::Percent(p), ac));
            all.push((Battery::Charging(p), ac));
        }
    }
    all
}

#[test]
fn the_network_lines_say_up_or_where_to_look() {
    assert_eq!(net_spoken(true, false), b"Network: connected");
    assert_eq!(
        net_spoken(false, false),
        b"Network: not connected; open Settings, Network to see why"
    );
    assert_eq!(net_spoken(false, true), NET_OFFLINE);
    assert!(NET_ONLINE.len() <= SPOKEN_MAX && NET_OFFLINE.len() <= SPOKEN_MAX);
}

#[test]
fn every_battery_line_fits_a_tooltip_and_is_plain_text() {
    for (b, ac) in every() {
        let s = said(b, ac);
        assert!(!s.is_empty() && s.len() <= SPOKEN_MAX, "{b:?} {ac:?}: {s}");
        assert!(s.is_ascii() && !s.contains('\n'), "{b:?} {ac:?}: {s}");
    }
}

#[test]
fn the_battery_lines_say_what_the_reading_says() {
    assert_eq!(said(Battery::Percent(57), Ac::Offline), "Battery 57%");
    assert_eq!(said(Battery::Percent(57), Ac::Unknown), "Battery 57%");
    assert_eq!(said(Battery::Percent(8), Ac::Offline), "Battery 8%, low: plug in the charger");
    assert_eq!(said(Battery::Charging(57), Ac::Unknown), "Battery 57%, charging");
    assert_eq!(said(Battery::Charging(100), Ac::Unknown), "Battery 100%, full");
    assert_eq!(said(Battery::Percent(100), Ac::Online), "Battery 100%, full");
    assert_eq!(said(Battery::Percent(57), Ac::Online), "Battery 57%, plugged in, not charging");
    assert_eq!(said(Battery::None, Ac::Unknown), "No battery");
    assert_eq!(said(Battery::Unavailable, Ac::Online), "Battery reading not available");
}

#[test]
fn low_is_ten_percent_and_never_said_with_the_charger_in() {
    assert_eq!(LOW_PERCENT, 10);
    assert!(said(Battery::Percent(10), Ac::Offline).ends_with("low: plug in the charger"));
    assert_eq!(said(Battery::Percent(11), Ac::Offline), "Battery 11%");
    assert_eq!(said(Battery::Percent(0), Ac::Unknown), "Battery 0%, low: plug in the charger");
    for p in 0..=LOW_PERCENT {
        assert!(!said(Battery::Charging(p), Ac::Unknown).contains("low"), "{p}");
        assert!(!said(Battery::Percent(p), Ac::Online).contains("low"), "{p}");
    }
}

/// What a person reads in an icon's tooltip is what a screen reader says
/// for it, word for word, for every reading.
#[test]
fn a_tooltip_reads_what_a_screen_reader_says() {
    let mut buf = [0u8; SPOKEN_MAX];
    for (b, ac) in every() {
        for net in [(true, false), (true, true), (false, false), (false, true)] {
            let n = tip(BarIcon::Battery, net, (b, ac, TimeLeft::Idle), &mut buf);
            assert_eq!(String::from_utf8(buf[..n].to_vec()).unwrap(), said(b, ac));
            let n = tip(BarIcon::Net, net, (b, ac, TimeLeft::Idle), &mut buf);
            assert_eq!(&buf[..n], net_spoken(net.0, net.1));
        }
    }
}

/// Settings' Power page warns at its own `LOW`: the bar warns at the same
/// charge, so the two never disagree about one battery.
#[test]
fn the_bar_warns_at_the_charge_settings_does() {
    let power = include_str!("../../../../capsule_settings/src/settings/state/power.rs");
    let low: u32 = power
        .lines()
        .find_map(|l| l.trim().strip_prefix("pub const LOW: u8 = "))
        .and_then(|v| v.strip_suffix(';'))
        .expect("Settings names its LOW")
        .parse()
        .unwrap();
    assert_eq!(low, LOW_PERCENT);
}

#[test]
fn no_charge_is_said_that_the_kernel_did_not_give() {
    for (b, ac) in every() {
        let s = said(b, ac);
        match b.percent() {
            None => assert!(!s.contains('%'), "{b:?}: {s}"),
            Some(p) => assert!(s.starts_with(&format!("Battery {}%", p.min(100))), "{b:?}: {s}"),
        }
    }
}

#[test]
fn the_charger_is_read_only_when_firmware_knows_it() {
    let w = PRESENT | 57;
    assert_eq!(Ac::from_state(w), Ac::Unknown);
    assert_eq!(Ac::from_state(w | AC_ONLINE), Ac::Unknown);
    assert_eq!(Ac::from_state(w | AC_KNOWN), Ac::Offline);
    assert_eq!(Ac::from_state(w | AC_KNOWN | AC_ONLINE), Ac::Online);
    assert_eq!(Ac::from_state(w | AC_KNOWN | AC_ONLINE | CHARGING), Ac::Online);
    for rc in [-19, -95, -1, i64::MIN] {
        assert_eq!(Ac::from_state(rc), Ac::Unknown, "{rc}");
    }
    let rc = w | AC_KNOWN | AC_ONLINE;
    assert_eq!(
        said(Battery::from_state(rc), Ac::from_state(rc)),
        "Battery 57%, plugged in, not charging"
    );
}

#[test]
fn low_is_said_and_coloured_by_one_rule() {
    for (b, ac) in every() {
        let low = said(b, ac).ends_with(", low: plug in the charger");
        assert_eq!(battery_low(b, ac), low, "{b:?} {ac:?}");
    }
    assert!(battery_low(Battery::Percent(LOW_PERCENT), Ac::Unknown));
    assert!(!battery_low(Battery::Percent(LOW_PERCENT + 1), Ac::Offline));
    assert!(!battery_low(Battery::Percent(3), Ac::Online));
    assert!(!battery_low(Battery::Charging(3), Ac::Offline));
}
