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
//! Whether an app is built and installed here for the store to start: its
//! folder in the home folder holds a manifest naming it, its program and
//! its start tag, as `nonos dev build` leaves them.

use alloc::format;

use nonos_app_skeleton::clients::vfs::{read_file, stat};
use nonos_dev::{layout, parse, MAX_MANIFEST};

use super::super::fs::pid;
use crate::term::cwd::HOME;
use crate::term::state::State;

/// The folder the store starts local apps from.
pub(super) fn home_of(name: &str) -> alloc::string::String {
    format!("{}/{name}", core::str::from_utf8(HOME).unwrap_or("/"))
}

pub fn installed(state: &mut State, name: &str) -> bool {
    let at = |rel: &str| format!("{}/{rel}", home_of(name));
    let owner = pid(state);
    let named = read_file(owner, at("app.manifest").as_bytes(), MAX_MANIFEST as u32)
        .ok()
        .and_then(|text| parse(&text).ok())
        .is_some_and(|m| m.name == name);
    let file = |rel: &str| matches!(stat(owner, at(rel).as_bytes()), Ok((_, false)));
    named && file(&layout::program(name)) && file(&layout::start_tag(name))
}
