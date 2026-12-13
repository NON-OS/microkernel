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

//! The form a request of `MkProcSpawn` names, for the start rule
//! (security::local_build::start_rule), read by the same tests of the
//! lengths, in the same order, as the branches of `run` in mod.rs.

use crate::security::local_build::start_rule::Form;

/// The form of a request whose form word was read (form.rs): `tool` as
/// `tool_form` answered it, `release` the release bit.
pub(super) fn start_form(
    tool: bool,
    release: bool,
    cert: u32,
    manifest: u32,
    trailer: u32,
) -> Form {
    if tool {
        return Form::Tool;
    }
    if cert == 0 {
        if release {
            return Form::Release;
        }
        if manifest == 0 && trailer == 0 {
            return Form::Copy;
        }
        return Form::Local;
    }
    Form::Signed
}
