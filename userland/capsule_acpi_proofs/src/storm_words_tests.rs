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

//! An event turned off for firing without end (server/storm_words.rs):
//! a wake event says which device stops waking on its own and how it comes
//! back; any other says what goes unseen. Each names its GPE.

#[path = "../../capsule_acpi/src/server/storm_words.rs"]
mod storm_words;

use storm_words::{
    CUT, CUT_END, DISABLED_END, STORMED, STORMED_END, UNREACHABLE, WAKE, WAKE_END, WAKE_GPE,
};

fn text(b: &[u8]) -> &str {
    core::str::from_utf8(b).unwrap()
}

#[test]
fn an_event_turned_off_says_what_goes_unseen() {
    let line = format!("{}6D{}", text(STORMED), text(STORMED_END));
    assert!(line.starts_with("A firmware event (GPE 6D) fired without end"), "{line}");
    assert!(line.ends_with("what it reports goes unseen while it is off") && line.len() < 256);
}

#[test]
fn a_wake_event_turned_off_names_its_device_and_how_it_comes_back() {
    let path = "\\_SB.PCI0.XHC";
    let line = format!("{}{path}{}6D{}", text(WAKE), text(WAKE_GPE), text(WAKE_END));
    assert!(line.starts_with("Wake: \\_SB.PCI0.XHC kept asking to wake without end (GPE 6D)"));
    assert!(line.ends_with("until its driver arms it again") && line.len() < 256, "{line}");
    assert!(!line.contains("storm") && !line.contains("bound"), "{line}");
}

#[test]
fn an_event_left_off_or_cut_short_says_for_how_long_and_what_goes_unseen() {
    let off = format!("{}16{}", text(STORMED), text(DISABLED_END));
    assert!(off.starts_with("A firmware event (GPE 16) whose code failed was turned off"), "{off}");
    let cut = format!("{}16{}8{}", text(STORMED), text(CUT), text(CUT_END));
    assert_eq!(
        cut,
        "A firmware event (GPE 16) kept running past its time and is left off for 8 seconds, \
         then tried again"
    );
    assert!(text(UNREACHABLE).contains("power button, lid and battery events go unseen"));
    for w in [off.as_str(), cut.as_str(), text(UNREACHABLE)] {
        assert!(w.len() < 256 && !w.contains("method") && !w.contains("storm"), "{w}");
    }
}
