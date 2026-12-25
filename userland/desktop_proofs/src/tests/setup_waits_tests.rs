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

//! A desktop setup that does not hold says why. The window manager and the
//! login screen asked their setup again and again and said nothing: on a
//! machine too short to map their surfaces, or with a service missing, no
//! window opened and the log was empty. Each now names a reason once, when
//! it first comes, as the shell and the compositor do.

const WM: &str = include_str!("../../../capsule_wm/src/wait_for_setup.rs");
const LOGIN: &str = include_str!("../../../capsule_login/src/wait_for_setup.rs");

#[test]
fn the_wm_and_the_login_screen_name_what_their_setup_waits_for() {
    for (who, src) in [("[WM]", WM), ("[LOGIN]", LOGIN)] {
        assert!(src.contains("Err(why)"), "{who} keeps the reason");
        assert!(src.contains("said != Some(why)"), "{who} says a reason once");
        assert!(src.contains(&format!("\"{who} setup waits: {{why}}; trying again\\n\"")), "{who}");
        assert!(!src.contains("Err(_) => {\n                for"), "{who} drops no reason unsaid");
    }
}

#[test]
fn the_wm_sleeps_between_tries_and_never_spins() {
    assert!(WM.contains("let _ = mk_idle_ms(RETRY_MS);"));
    assert!(!WM.contains("mk_yield"), "a yield hands the processor to none of lower rank");
}
