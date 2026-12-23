// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Saying, once, which disk the block layer settled on.

use alloc::format;
use alloc::string::String;

use super::backend::Backend;
use super::gpt::{Extent, Places};

/// The tools extent is named too: every toolchain read is placed by it,
/// and a kept disk without one serves no bundle.
pub(super) fn announce(b: Backend, p: &Places, t: Option<Extent>) -> Backend {
    let (store, plan) = (p.store.first, p.plan.first);
    let disk = (b.disk.announced)(b.key);
    let tools = t.map_or_else(
        || String::from("no tools partition"),
        |e| format!("tools at LBA {} for {} sectors", e.first, e.sectors),
    );
    let line =
        format!("[BLOCK] NONOS disk on {disk}: store at LBA {store}, plan at LBA {plan}, {tools}");
    crate::sys::serial::println(line.as_bytes());
    crate::log::info!("{}", line);
    b
}
