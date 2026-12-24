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

//! The tags of the ANS. The admin and the I/O ring share one space, since a
//! tag is also the index of the TCB of the command; the admin ring has tag 0,
//! tag 1 is left out, and the I/O ring has 2 to 62, as Linux splits them
//! (AsahiLinux/linux at 8488d50bbc52, drivers/nvme/host/apple.c,
//! `apple_nvme_alloc_tagsets`: one admin tag, two reserved in the I/O set,
//! whose depth is 63). A tag out holds the buffer of its command. The I/O
//! tags go out in turn, so that one is long idle before its next command and
//! a completion said twice names a tag that is not out.

use core::ops::Range;

use super::ans_command::Buffer;
use super::ans_regs::TAGS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    Admin,
    Io,
}

impl Ring {
    pub const fn tags(self) -> Range<usize> {
        match self {
            Ring::Admin => 0..1,
            Ring::Io => 2..TAGS - 1,
        }
    }
}

struct Out {
    ring: Ring,
    due: u64,
    buffer: Option<Buffer>,
}

pub struct Tags {
    out: [Option<Out>; TAGS],
    /// Where the search for a free I/O tag begins.
    next: usize,
}

impl Default for Tags {
    fn default() -> Self {
        Tags { out: [const { None }; TAGS], next: 0 }
    }
}

impl Tags {
    /// The tag of this ring that is not out and whose turn it is.
    pub fn free(&self, ring: Ring) -> Option<u8> {
        let free = ring.tags().filter(|&t| self.out[t].is_none());
        free.min_by_key(|&t| (t < self.next, t)).map(|t| t as u8)
    }

    /// Put a free tag out with its buffer until `due`.
    pub fn put(&mut self, tag: u8, ring: Ring, due: u64, buffer: Option<Buffer>) {
        if let Some(slot) = self.out.get_mut(usize::from(tag)) {
            *slot = Some(Out { ring, due, buffer });
            self.next = usize::from(tag) + 1;
        }
    }

    /// The ring a tag is out on.
    pub fn ring(&self, tag: u8) -> Option<Ring> {
        self.out.get(usize::from(tag))?.as_ref().map(|o| o.ring)
    }

    /// The command of the tag is over: its buffer.
    pub fn release(&mut self, tag: u8) -> Option<Buffer> {
        self.out.get_mut(usize::from(tag))?.take()?.buffer
    }

    /// A tag whose command is past its deadline.
    pub fn overdue(&self, now: u64) -> Option<u8> {
        self.out.iter().position(|o| o.as_ref().is_some_and(|o| o.due <= now)).map(|t| t as u8)
    }

    pub fn count(&self) -> usize {
        self.out.iter().flatten().count()
    }

    /// The buffer of any tag out, and its tag free.
    pub fn drain(&mut self) -> Option<Buffer> {
        self.out.iter_mut().filter_map(Option::take).find_map(|o| o.buffer)
    }
}
