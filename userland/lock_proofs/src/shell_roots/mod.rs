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

//! The shell half of the kept release roots, from the capsule source
//! (capsule_desktop_shell/src/state/roots): what the store shows becomes a
//! hand-over or is held back, each keyring answer settles the boot, a
//! newer list is written only over the record that was handed over, once,
//! and said once when it fails, and a service with no answer is asked less.

#[path = "../../../capsule_desktop_shell/src/state/roots/files.rs"]
pub mod files;
#[path = "../../../capsule_desktop_shell/src/state/roots/found.rs"]
pub mod found;
#[path = "../../../capsule_desktop_shell/src/state/roots/keep.rs"]
pub mod keep;
#[path = "../../../capsule_desktop_shell/src/state/roots/pace.rs"]
pub mod pace;
#[path = "../../../capsule_desktop_shell/src/state/roots/removed.rs"]
pub mod removed;
#[path = "../../../capsule_desktop_shell/src/state/roots/seen.rs"]
pub mod seen;
#[path = "../../../capsule_desktop_shell/src/state/roots/standing.rs"]
pub mod standing;
#[path = "../../../capsule_desktop_shell/src/state/roots/step.rs"]
pub mod step;
#[path = "../../../capsule_desktop_shell/src/state/roots/toast.rs"]
pub mod toast;
#[path = "../../../capsule_desktop_shell/src/state/roots/words.rs"]
pub mod words;

mod fake;
mod tests_found;
mod tests_handed;
mod tests_keep;
mod tests_pace;
mod tests_removed;
mod tests_seen;
mod tests_standing;
mod tests_toast;
mod tests_words;
