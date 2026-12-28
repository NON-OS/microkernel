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

//! `capsule_install/src/install`, every module public to the tests.

#[path = "../../capsule_install/src/install/carry.rs"]
pub mod carry;
#[path = "../../capsule_install/src/install/event/mod.rs"]
pub mod event;
#[path = "../../capsule_install/src/install/format.rs"]
pub mod format;
#[path = "../../capsule_install/src/install/handover/mod.rs"]
pub mod handover;
#[path = "../../capsule_install/src/install/job/mod.rs"]
pub mod job;
#[path = "../../capsule_install/src/install/proofs/mod.rs"]
pub mod proofs;
#[path = "../../capsule_install/src/install/rescan.rs"]
pub mod rescan;
#[path = "../../capsule_install/src/install/said.rs"]
pub mod said;
#[path = "../../capsule_install/src/install/source/mod.rs"]
pub mod source;
#[path = "../../capsule_install/src/install/state/mod.rs"]
pub mod state;
#[path = "../../capsule_install/src/install/survey.rs"]
pub mod survey;
#[path = "../../capsule_install/src/install/tpm_owner/mod.rs"]
pub mod tpm_owner;
#[path = "../../capsule_install/src/install/ui/mod.rs"]
pub mod ui;

#[path = "../../capsule_install/src/install/full/open.rs"]
pub mod full_open;
/// Whether the installer has the whole screen, and whether setup left its
/// answers: read off the running system in the capsule
/// (`capsule_install/src/install/full/active.rs`), set by a test here.
/// How long the full-screen loop waits for a key.
#[path = "../../capsule_install/src/install/full/wait.rs"]
pub mod full_wait;

pub mod full {
    use std::cell::Cell;

    pub use super::full_open as open;
    pub use super::full_wait as wait;

    thread_local! {
        static ACTIVE: Cell<bool> = const { Cell::new(true) };
        static KEPT: Cell<bool> = const { Cell::new(true) };
    }

    pub fn set(active: bool, kept: bool) {
        ACTIVE.set(active);
        KEPT.set(kept);
    }

    pub fn active() -> bool {
        ACTIVE.get()
    }

    pub fn setup_kept() -> bool {
        KEPT.get()
    }
}
