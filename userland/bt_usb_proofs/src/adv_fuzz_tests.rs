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

//! The advertisement parsers fed events cut short, grown past their end,
//! with counts and lengths at their extremes and fields repeated, from
//! `corpus/adv`: the HCI event, the LE Meta split, the Advertising and
//! Directed Advertising Reports, and what the link reads of a report
//! (link/pick.rs): whether it may be connected to, names the HID service
//! and the name it gives. Each refuses what it cannot read: no panic,
//! nothing handed back from past the end of the event, no report data
//! over 31 octets and no name kept over the 29 a bond holds.

use crate::link::pick::{connectable, hid_advertiser, name_in};
use crate::wifi_fuzz::{each, inputs, unhex};
use nonos_bt_proto::{Name, NAME_MAX};
use nonos_bt_wire::hci::directed::directed_reports;
use nonos_bt_wire::hci::event_code::{
    LE_ADVERTISING_REPORT, LE_DIRECTED_ADVERTISING_REPORT, LE_META,
};
use nonos_bt_wire::hci::le_meta::split;
use nonos_bt_wire::hci::parse_event;
use nonos_bt_wire::hci::reports::adv_reports;

const EVENTS: [&str; 4] = [
    include_str!("../corpus/adv/keyboard.hex"),
    include_str!("../corpus/adv/three.hex"),
    include_str!("../corpus/adv/longest_name.hex"),
    include_str!("../corpus/adv/directed.hex"),
];

/// One event as the link reads it while looking (link/heard.rs).
fn heard(event: &[u8]) {
    let Ok(e) = parse_event(event) else { return };
    assert!(within(event, e.params));
    if e.code != LE_META {
        return;
    }
    let Ok((code, sub)) = split(e.params) else { return };
    if code == LE_DIRECTED_ADVERTISING_REPORT {
        let _ = directed_reports(sub);
    }
    if code != LE_ADVERTISING_REPORT {
        return;
    }
    let Ok(reports) = adv_reports(sub) else { return };
    for r in &reports {
        assert!(r.data.len() <= 31 && within(sub, r.data));
        let _ = (connectable(r), hid_advertiser(r));
        let name = name_in(r);
        assert!(within(r.data, name));
        let kept = Name::new(name);
        assert!(kept.as_bytes().len() <= NAME_MAX);
        assert!(name.starts_with(kept.as_bytes()), "a name is cut, never changed");
    }
}

#[test]
fn advertisements_cut_grown_and_repeated_are_read_or_refused() {
    let all = inputs(&EVENTS, 0x5eed_ad5e, 5_000);
    assert!(all.len() > EVENTS.len() * 5_000);
    each(&all, heard);
}

/// The reports and structures of an event taken as they come, whatever
/// the count and lengths claim: a subevent body walked with no event
/// header around it to bound it first.
#[test]
fn report_lists_alone_are_read_or_refused() {
    let subs: Vec<Vec<u8>> = EVENTS.iter().map(|t| unhex(t)[3..].to_vec()).collect();
    let texts: Vec<String> =
        subs.iter().map(|s| s.iter().map(|b| format!("{b:02x}")).collect()).collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    each(&inputs(&texts, 0x5eed_5ab5, 5_000), |sub| {
        if let Ok(reports) = adv_reports(sub) {
            for r in &reports {
                assert!(within(sub, r.data) && within(r.data, name_in(r)));
                let _ = hid_advertiser(r);
            }
        }
        let _ = directed_reports(sub);
    });
}

#[test]
fn a_name_structure_repeated_to_the_end_gives_the_first() {
    let ev = unhex(EVENTS[0]);
    let sub = &ev[3..];
    let r = &adv_reports(sub).unwrap()[0];
    assert_eq!(name_in(r), b"Keyboard");
    // The data holds at most 31 octets: a report claiming more is refused.
    let mut long = sub.to_vec();
    long[8] = 32;
    long.splice(9..9, [0x02, 0x09, b'X']);
    assert!(adv_reports(&long).is_err());
}

/// Whether `inner` lies within `outer`: a parser handed back no octets
/// from past the end of what it was given.
pub fn within(outer: &[u8], inner: &[u8]) -> bool {
    let (o, i) = (outer.as_ptr() as usize, inner.as_ptr() as usize);
    inner.is_empty() || (i >= o && i + inner.len() <= o + outer.len())
}
