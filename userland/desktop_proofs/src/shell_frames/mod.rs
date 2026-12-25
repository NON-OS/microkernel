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

//! How the shell's frames reach their surfaces, its toasts, and the system
//! keys the router hands it.

// How the shell's chrome and desk frames reach their surfaces: drawn off
// screen and copied over after, so a composite never reads half a frame.
#[path = "../../../capsule_desktop_shell/src/render/whole_frame.rs"]
pub mod whole_frame;

// How far the shell's heap may grow: a back frame each for desk and chrome.
#[path = "../../../capsule_desktop_shell/src/heap_size.rs"]
pub mod shell_heap_size;

// When the heap would not hold that back frame: said once, asked again later.
#[path = "../../../capsule_desktop_shell/src/render/back_refused.rs"]
pub mod back_refused;

// What became of the desk's frame and the chrome's once shown, and whether a
// damage commit is owed after them.
#[path = "../../../capsule_desktop_shell/src/render/changed_rows.rs"]
pub mod changed_rows;

#[path = "../../../capsule_desktop_shell/src/render/chrome/sent.rs"]
pub mod chrome_sent;

// How far a shadowed panel's damage must reach.
#[path = "../../../capsule_desktop_shell/src/render/shadow_reach.rs"]
pub mod shadow_reach;

// The toast queue, whose generation tells the shell when its chrome frame
// no longer shows the toasts it holds. A toast's tone is marked through
// `crate::sound`, which plays nothing here, and what it says to a screen
// reader is kept there for a test to read back.
#[path = "."]
pub mod toast_state {
    pub use crate::store_state::NotifyLevel;
    #[path = "../../../capsule_desktop_shell/src/state/toast/mod.rs"]
    pub mod toast;
    #[path = "../../../capsule_desktop_shell/src/state/toasts/mod.rs"]
    pub mod toasts;
}

pub mod sound {
    use std::cell::RefCell;

    pub fn mark(_level: crate::toast_state::NotifyLevel) {}

    std::thread_local! {
        static SAID: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
    }

    /// The held log a screen reader reads, as the lines said to it on this
    /// thread, kept for a test to read back.
    pub fn speak(line: &[u8]) {
        SAID.with(|s| s.borrow_mut().push(line.to_vec()));
    }

    /// The lines said since the last call, oldest first.
    pub fn said() -> Vec<String> {
        SAID.with(|s| {
            s.borrow_mut().drain(..).map(|l| String::from_utf8_lossy(&l).into_owned()).collect()
        })
    }
}

#[path = "../../../capsule_desktop_shell/src/vfs_client/constants.rs"]
pub mod vfs_constants;

// What the shell does with the system keys the input router hands it whatever
// has focus: the volume keys' steps, the request they send and the notice they
// put up, the power key and the confirmation it asks for. Beside them, the
// router's own list of those keys.
#[path = "."]
pub mod shell_system_keys {
    #[path = "../../../capsule_desktop_shell/src/state/brightness.rs"]
    pub mod brightness;
    #[path = "../../../capsule_desktop_shell/src/state/input_source_rule.rs"]
    pub mod input_source_rule;
    #[path = "../../../capsule_desktop_shell/src/state/lid.rs"]
    pub mod lid;
    #[path = "../../../capsule_desktop_shell/src/state/power_off.rs"]
    pub mod power_off;
    #[path = "../../../capsule_desktop_shell/src/state/system_key.rs"]
    pub mod system_key;
    #[path = "../../../capsule_desktop_shell/src/state/volume/mod.rs"]
    pub mod volume;
}

// The lock screen and its passphrase prompts, as state: keys, the keyring's
// answers, the verifier's standing, and where each output's field sits.
#[path = "../../../capsule_desktop_shell/src/state/lock/mod.rs"]
pub mod shell_lock;

#[path = "../../../capsule_input_router/src/route/shell_keys.rs"]
pub mod router_shell_keys;
