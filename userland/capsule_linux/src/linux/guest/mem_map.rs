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

//! Backing a span of a guest with pages.

use crate::linux::abi::errno;

use super::handle::Guest;
use super::layout::USER_MAX;
use super::mem::{maps_full, span_within};
use super::mem_span::map_span;
use super::region::{peer_prot, Region};

impl Guest {
    /// Pages covering `[addr, addr + len)`.
    pub fn map(&mut self, addr: u64, len: u64, write: bool, exec: bool) -> i64 {
        /* Bounded by the top of the guest's area, which is the stack. */
        let Some((start, span)) = span_within(addr, len, USER_MAX) else {
            return -1;
        };
        if maps_full(self.regions.len(), self.regions.len() + 1) {
            return -1;
        }
        /* Code is filled at once from proved bytes; the rest when touched. */
        let lazy = if exec { 0 } else { nonos_libc::peer::PEER_PROT_LAZY };
        /* Counted by span, as a touch of a lazy page takes its frame then. */
        let Some(add) = self.take_span(start, span) else {
            return -errno::ENOMEM;
        };
        let rc = map_span(self.pid, start, span, peer_prot(write, exec, true) | lazy);
        if rc < 0 {
            crate::linux::boxed::give_pages(add);
            return rc;
        }
        /*
         * Remembered because fork copies a guest by walking what its
         * supervisor gave it. The newest mapping is the only record of its
         * span, as on Linux.
         */
        self.regions.push(Region {
            at: start,
            len: span,
            write,
            exec,
            access: true,
            unproven: false,
            backed: true,
            kept: false,
        });
        self.pages.add(add);
        0
    }
}
