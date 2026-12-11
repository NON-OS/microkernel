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

//! Debug ring layout: the 4096-entry `DbgRing` with magic and head, and
//! `DbgEntry`, all-atomic fields so writers and readers may race.

use core::sync::atomic::{AtomicU32, AtomicU8};

pub(super) const RING_LEN: usize = 4096;
pub(super) const RING_MASK: u32 = (RING_LEN - 1) as u32;
pub(super) const MAGIC: u32 = u32::from_le_bytes(*b"NDBG");

/// One record. Every field is atomic, so any CPU or interrupt may write a
/// slot while another reads it: a reader can see a slot half rewritten,
/// never undefined behaviour. The layout is that of the plain integers.
#[repr(C, align(32))]
pub(super) struct DbgEntry {
    pub(super) tag: AtomicU32,
    pub(super) ts: AtomicU32,
    pub(super) cpu: AtomicU32,
    pub(super) pid: AtomicU32,
    pub(super) payload: [AtomicU8; 16],
}

impl DbgEntry {
    pub(super) const ZERO: Self = Self {
        tag: AtomicU32::new(0),
        ts: AtomicU32::new(0),
        cpu: AtomicU32::new(0),
        pid: AtomicU32::new(0),
        payload: [const { AtomicU8::new(0) }; 16],
    };
}

#[repr(C)]
pub(super) struct DbgRing {
    pub(super) magic: AtomicU32,
    pub(super) _pad: u32,
    pub(super) head: AtomicU32,
    pub(super) _pad2: u32,
    pub(super) entries: [DbgEntry; RING_LEN],
}
