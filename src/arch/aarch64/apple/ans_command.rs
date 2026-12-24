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

//! Every command the ANS can be sent. The SSD holds macOS, so a namespace is
//! only identified and read, and each command names namespace 1 or none.
//! The admin commands are the three that start the I/O rings. A write, a
//! flush, a trim, a format, a feature or another namespace cannot be written
//! down here.

pub use super::ans_buffer::{Buffer, PAGE, TRANSFER_MAX};
use super::ans_entry::{EntryOf, Nsid, Opcode};

/// The entries of an I/O ring, of commands and of completions.
pub const IO_DEPTH: u16 = 64;

/// A read of namespace 1, which only `Namespace::read` (ans_read.rs) makes.
/// Its buffer says how many blocks.
#[derive(Debug, PartialEq, Eq)]
pub struct Read {
    pub(super) lba: u64,
    pub(super) buffer: Buffer,
}

impl Read {
    pub(super) fn entry(&self) -> EntryOf {
        let (pa, blocks) = (self.buffer.pa(), self.buffer.blocks());
        EntryOf {
            opcode: Opcode::Read,
            nsid: Nsid::One,
            prp1: pa,
            prp2: if blocks > 1 { pa + PAGE } else { 0 },
            // The length of a command counts blocks from 0.
            dwords: [self.lba as u32, (self.lba >> 32) as u32, blocks - 1],
        }
    }
}

/// The admin commands of a start, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admin {
    /// Identify, CNS 0: the page of namespace 1, to the page at `to`.
    IdentifyOne {
        to: u64,
    },
    CreateIoCq {
        ring: u64,
    },
    CreateIoSq {
        ring: u64,
    },
}

impl Admin {
    pub(super) fn entry(self) -> EntryOf {
        const RING_ONE: u32 = (IO_DEPTH as u32 - 1) << 16 | 1;
        let (opcode, nsid, prp1, dwords) = match self {
            Admin::IdentifyOne { to } => (Opcode::Identify, Nsid::One, to, [0; 3]),
            // Contiguous, interrupts on, vector 0.
            Admin::CreateIoCq { ring } => {
                (Opcode::CreateIoCq, Nsid::None, ring, [RING_ONE, 0b11, 0])
            }
            // Contiguous, completing to ring 1.
            Admin::CreateIoSq { ring } => {
                (Opcode::CreateIoSq, Nsid::None, ring, [RING_ONE, 1 << 16 | 1, 0])
            }
        };
        EntryOf { opcode, nsid, prp1, prp2: 0, dwords }
    }
}
