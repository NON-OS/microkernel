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

//! The video player from the keyboard: each control only a click reached
//! has a key, Ctrl or Alt on the library pages since letters type into the
//! search, and a key without them still types.

use apps_proofs::catalog::folders::ROOTS;
use apps_proofs::ui::screen::{Route, NAV};
use apps_proofs::video_event::action::Action;
use apps_proofs::video_event::key::{from_key, from_library_chord, from_library_key};

#[test]
fn the_library_pages_and_view_have_keys() {
    for (i, route) in NAV.iter().enumerate() {
        assert_eq!(from_library_chord(0x31 + i as u32, true, false), Action::Goto(*route));
    }
    assert_eq!(from_library_chord(u32::from(b'g'), true, false), Action::ToggleGrid);
    assert_eq!(from_library_chord(u32::from(b'G'), true, false), Action::ToggleGrid);
}

#[test]
fn every_folder_has_a_key() {
    assert_eq!(from_library_chord(0x30, false, true), Action::Folder(None));
    for i in 0..ROOTS.len() {
        assert_eq!(from_library_chord(0x31 + i as u32, false, true), Action::Folder(Some(i)));
    }
    assert_eq!(from_library_chord(0x31 + ROOTS.len() as u32, false, true), Action::None);
}

#[test]
fn the_player_opens_its_details_and_plain_keys_still_type() {
    assert_eq!(from_key(u32::from(b'i')), Action::Goto(Route::Details));
    assert_eq!(from_library_key(u32::from(b'g')), Action::Type(b'g'));
    assert_eq!(from_library_chord(u32::from(b'g'), false, false), Action::None);
}
