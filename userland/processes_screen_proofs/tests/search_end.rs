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

//! An app found by name and ended from the keyboard alone: `/`, the name,
//! Enter, then k twice. Enter hands the keys back to the table with the
//! search kept, and End Process aims at the row the search shows, never at
//! one it hides.

use nonos_app_skeleton::{App, InputEvent, InputKind, KEY_ENTER, KEY_ESC};
use nonos_libc::host_child_calls;
use processes_screen_proofs::pm::ProcessManager;

/* The demo machine lists nonos-settings as pid 52 (demo_screen_proofs
 * libc_shim machine.rs), an ordinary app the window may end. */
const SETTINGS: u64 = 52;
const SIGTERM: u64 = 15;

fn keys(codes: &[u32]) -> Vec<(u64, &'static str, u64)> {
    let mut pm = ProcessManager::new();
    pm.on_tick();
    let _ = host_child_calls();
    for &code in codes {
        let (flags, x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0, 0);
        pm.on_event(InputEvent {
            kind: InputKind::KeyDown,
            flags,
            code,
            x,
            y,
            delta_x,
            delta_y,
            timestamp_ns,
        });
    }
    host_child_calls()
}

fn typed(words: &[u8]) -> Vec<u32> {
    words.iter().map(|&b| u32::from(b)).collect()
}

#[test]
fn enter_after_a_search_lets_k_end_the_app_it_found() {
    let mut codes = typed(b"/settings");
    codes.extend([KEY_ENTER]);
    codes.extend(typed(b"kk"));
    assert_eq!(keys(&codes), [(SETTINGS, "kill", SIGTERM)], "the app the search found");
}

#[test]
fn without_enter_k_is_typed_into_the_search() {
    assert_eq!(keys(&typed(b"/settingskk")), [], "the field still holds the keys");
}

#[test]
fn escape_still_empties_the_search_and_ends_nothing() {
    let mut codes = typed(b"/settings");
    codes.extend([KEY_ESC]);
    assert_eq!(keys(&codes), [], "Escape ends no process");
}
