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

//! The Wi-Fi page says which networks join as the join engine runs them:
//! WPA2 and WPA3 with a password join, an open network is refused. The
//! engine's own source is read, so the note cannot drift from it again.

use crate::settings::schema::blocks_for;
use crate::settings::section::Section;

const FAILURE: &str = include_str!("../../../nonos_wifi_core/src/mlme/failure.rs");
const POLICY: &str = include_str!("../../../nonos_wifi_core/src/rsn/select/joinpolicy.rs");

fn connection_note() -> &'static str {
    let block = blocks_for(Section::Wifi).iter().find(|b| b.title == "Connection");
    block.and_then(|b| b.note).expect("the Wi-Fi page has a Connection card with a note")
}

#[test]
fn the_connection_note_says_what_joins() {
    let note = connection_note();
    assert!(note.contains("WPA2") && note.contains("WPA3"), "{note}");
    assert!(note.contains("Open networks are refused"), "{note}");
    assert!(!note.contains("cannot be joined"), "{note}");
    assert!(!note.contains("SAE"), "the note names no protocol: {note}");
}

#[test]
fn the_engine_refuses_open_and_takes_wpa3() {
    assert!(FAILURE.contains("OpenNetwork,"), "an open network is a join failure");
    assert!(POLICY.contains("SAE is taken whenever the access point offers it"));
}
