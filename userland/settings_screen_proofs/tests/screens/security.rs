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

//! The Security page's installed software row, reached by End: it reads as a
//! request to setup before it is made and as one made after, and the page
//! says setup alone decides.

use nonos_app_skeleton::KEY_END;
use settings_screen_proofs::settings::schema::rows::{Action, Tone};
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::action_value::resolve;

use crate::golden::check;
use crate::power::{general, key, shot};

fn security(asked: bool) -> State {
    let mut s = general(1);
    s.section = Section::Security;
    s.ask_marked = asked;
    key(&mut s, KEY_END);
    s
}

/// The value and the goldens, checked from the one test that changes the
/// text size.
pub fn matches_its_goldens() {
    let ask = Action::AskInstalledSoftware;
    assert_eq!(resolve(&security(false), ask), ("Press Enter to ask", Tone::Idle));
    assert_eq!(resolve(&security(true), ask), ("Setup asks at the next start", Tone::Ok));
    let (unasked, asked) = (shot(&security(false)), shot(&security(true)));
    assert!(unasked.px != asked.px, "a request made reads as made");
    check("settings_security_ask_usual", &unasked);
    check("settings_security_asked_usual", &asked);
}
