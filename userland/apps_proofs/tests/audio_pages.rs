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

//! Every page of Music from the keyboard: Ctrl+1 to Ctrl+5 the sidebar's
//! pages in its order and Ctrl+6 Settings, and a digit without Ctrl, or one
//! past the last page, is no page.

use apps_proofs::audio_ui::view::{page_key, View, NAV};

#[test]
fn ctrl_and_a_digit_reach_each_page_in_the_sidebar_order() {
    for (i, &(view, _)) in NAV.iter().enumerate() {
        assert_eq!(page_key(0x31 + i as u32, true), Some(view), "Ctrl+{}", i + 1);
    }
    assert_eq!(page_key(0x31 + NAV.len() as u32, true), Some(View::Settings));
    assert_eq!(page_key(0x31 + NAV.len() as u32 + 1, true), None);
    assert_eq!(page_key(0x30, true), None);
}

#[test]
fn a_digit_alone_is_no_page() {
    for d in 0x30..=0x39 {
        assert_eq!(page_key(d, false), None);
    }
}
