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
//! The entries of a launch list: the desktop's apps and tools, then the
//! installed apps. The apps and tools are the shell's own constants and
//! always fit. The installed names come from the installer, so one the wire
//! cannot carry (past LABEL_MAX, or holding a control byte) is left out, and
//! once the list is full the rest are: either way the list still answers,
//! rather than one installed name costing the Terminal every app.

use nonos_launch_proto::{Entry, Kind, ListWriter, WireError};

use crate::state::{Context, LAUNCHER_APPS, TOOL_APPS};

pub(super) fn write_entries(ctx: &Context, out: &mut [u8]) -> Result<usize, WireError> {
    let mut w = ListWriter::new(out, 1)?;
    for (i, app) in LAUNCHER_APPS.iter().enumerate() {
        let open = ctx.taskbar.open.get(i).copied().unwrap_or(false);
        w.push(Entry { kind: Kind::App, open, label: app.label })?;
    }
    for tool in TOOL_APPS.iter().filter(|t| ctx.tools_here.has(t.service)) {
        w.push(Entry { kind: Kind::Tool, open: false, label: tool.label })?;
    }
    for name in ctx.store_apps.installed_apps.iter() {
        match w.push(Entry { kind: Kind::Installed, open: false, label: name }) {
            Ok(()) | Err(WireError::Label) => {}
            Err(_) => break,
        }
    }
    Ok(w.finish())
}
