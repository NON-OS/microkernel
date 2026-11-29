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

//! A protection change over a span that may be backed only in part: each
//! run of backed pages takes it in the page tables, and a page not backed
//! takes it from its lazy span (mod.rs) when it is filled.

use crate::memory::addr::VirtAddr;
use crate::memory::paging::manager::{protect_span_in_asid, translate_in_asid};
use crate::memory::paging::types::PagePermissions;

use super::super::peer_guard::PAGE;

/// `[addr, addr + len)` of `asid` given `perms`; false when a page of it is
/// neither backed nor in a lazy span, which the guest was never given.
pub(in crate::process::foreign) fn protect(
    asid: u32,
    addr: u64,
    len: u64,
    perms: PagePermissions,
) -> bool {
    let pages = len.div_ceil(PAGE);
    let mut whole = true;
    let mut run: Option<u64> = None;
    for i in 0..=pages {
        let va = addr + i * PAGE;
        if i < pages && translate_in_asid(asid, VirtAddr::new(va)).is_some() {
            run.get_or_insert(va);
            continue;
        }
        if let Some(at) = run.take() {
            let n = ((va - at) / PAGE) as usize;
            whole &= protect_span_in_asid(asid, VirtAddr::new(at), n, perms);
        }
        if i < pages && super::covering(asid, va).is_none() {
            whole = false;
        }
    }
    whole
}
