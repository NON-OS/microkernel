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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingError {
    /// A ring size, in dwords, that is not a power of two.
    NotPowerOfTwo { size: u32 },
    /// A ring smaller than RING_MIN dwords.
    TooSmall { size: u32 },
    /// The buffer handed in is not the size of the ring.
    BufferSize { have: usize, want: u32 },
    /// Nothing to write.
    Empty,
    /// The words do not fit in the free space; nothing was written.
    Full { need: usize, free: u32 },
    /// The CP reported a read pointer outside the ring.
    RptrOutOfRange { rptr: u32 },
    /// The CP reported a read pointer past what was written.
    RptrPastWptr { rptr: u32, wptr: u32 },
    /// The header of the packet could not be made.
    Packet(Pm4Error),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pm4Error {
    /// A type-3 packet carries at least one body dword.
    BodyEmpty,
    /// More body dwords than the 14-bit count holds.
    BodyTooLong { len: usize },
    /// A header of packet type 0, 1 or 2.
    NotType3 { packet_type: u8 },
    /// Bits 7:2 of a type-3 header are reserved and must be zero.
    Reserved { bits: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameError {
    /// The buffer handed in is not the size of the ring.
    BufferSize { have: usize, want: u32 },
    /// The word at ring index `at`, where a header should be, is not one.
    Header { at: u32, error: Pm4Error },
    /// The header at `at` counts more body dwords than were written.
    Truncated { at: u32, body: u32, left: u32 },
}
