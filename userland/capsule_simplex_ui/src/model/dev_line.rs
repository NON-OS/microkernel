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

//! On a development image alone, the one-time link the core made, as one
//! serial line, so a test rig on another machine can connect to it. The
//! line exists only in a build with the `invitation-line` feature, which
//! Capsule.mk names in CAPSULE_DEV_CARGO_FEATURES alone; a release build
//! has no such line and no text of it.

use alloc::string::String;

/// The serial line for a one-time link the core made, in a development
/// build; None in every other.
#[cfg(feature = "invitation-line")]
pub fn invitation_line(link: &str) -> Option<String> {
    let link = crate::proto::clean::words(link);
    Some(alloc::format!("[SIMPLEX] invitation: {link}"))
}

/// The serial line for a one-time link the core made, in a development
/// build; None in every other.
#[cfg(not(feature = "invitation-line"))]
pub fn invitation_line(_link: &str) -> Option<String> {
    None
}
