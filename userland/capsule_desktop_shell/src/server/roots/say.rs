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

//! A line in the debug record, and a toast when the person loses something.

use nonos_libc::slice::debug_held::debug_line_if_held;

use crate::state::{Context, NotifyLevel};

pub(super) fn say(ctx: &mut Context, line: &[u8], toast: Option<&[u8]>) {
    let _ = debug_line_if_held(line);
    if let Some(text) = toast {
        ctx.toasts.push(text, NotifyLevel::Warn, crate::server::toast_clock::now());
    }
}
