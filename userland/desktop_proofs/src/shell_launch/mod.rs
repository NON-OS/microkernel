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
//! The launch requests a Terminal makes of the shell (OP_LAUNCH_LIST,
//! OP_LAUNCH): the list generation, who may ask, and the handlers' pins.

// The launch list a Terminal was last answered, and its generation.
#[path = "../../../capsule_desktop_shell/src/state/ctx/launch_list.rs"]
pub mod launch_list;

// Who may ask the shell for its launch list or a launch.
#[path = "../../../capsule_desktop_shell/src/server/handlers/launch_by_name/may_ask.rs"]
pub mod may_ask;

// Which answers a consent prompt the request of a Terminal raised takes.
#[path = "../../../capsule_desktop_shell/src/state/ctx/consent_guard.rs"]
pub mod consent_guard;

// When a person last pressed, for the focus grants of the shell.
#[path = "../../../capsule_desktop_shell/src/state/person_input.rs"]
pub mod person_input;

#[cfg(test)]
mod consent_tests;
#[cfg(test)]
mod grant_tests;
#[cfg(test)]
mod generation_tests;
#[cfg(test)]
mod pins;
#[cfg(test)]
mod sender_tests;
