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

//! The displays' rows on Appearance (`settings::screens`), and how these and
//! the Accessibility page are put back at the next start.

/// The compositor's answer, which Settings reads.
#[path = "../../../../compositor/src/display/arrange_wire.rs"]
mod arrange_wire;
/// The compositor's side of the Accessibility page: what it takes.
#[path = "."]
pub mod compositor {
    #[path = "../../../../compositor/src/display/access_rule.rs"]
    pub mod access_rule;
    #[path = "../../../../compositor/src/display/access_wire.rs"]
    mod access_wire;
}
/// The shell's side of keeping them: what it replays, and when.
#[path = "."]
mod shell_keep {
    #[path = "../../../../capsule_desktop_shell/src/state/display_keep.rs"]
    pub mod display_keep;
    #[path = "../../../../capsule_desktop_shell/src/state/display_start.rs"]
    pub mod display_start;
    #[path = "../../../../capsule_desktop_shell/src/state/display_told.rs"]
    pub mod display_told;
}
mod access_keep_tests;
mod brightness_tests;
mod keep_tests;
mod replay_tests;
mod start_tests;
mod step_tests;
mod wire_tests;
