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

//! What the shell asks of the store for the sealed list. The server answers
//! over vfs (server/roots/disk.rs); the host proofs answer over the vfs
//! store and block layer on a disk in memory, with the power cut at will.

use alloc::vec::Vec;

/// What a stat of the file says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// The store said no file is there.
    Absent,
    /// A file of this many bytes.
    Is(u64),
    /// vfs gave no answer in time: asked again.
    NoAnswer,
    /// A refusal, or something that is not a file.
    Unknown,
}

/// What a read of the file gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read {
    Bytes(Vec<u8>),
    /// vfs gave no answer in time: asked again.
    NoAnswer,
    Refused,
}

pub trait Files {
    /// The store status code, whether the whole store settled, and whether
    /// the records the boot asks about first are all in. None with no answer.
    fn store(&mut self) -> Option<(u32, bool, bool)>;
    fn size(&mut self) -> Size;
    /// The file, at most `most` bytes of it.
    fn read(&mut self, most: usize) -> Read;
    /// Whether this boot keeps what is written.
    fn keeping(&mut self) -> bool;
    fn make_dirs(&mut self);
    /// Let go of the copy the store loaded, which the shell does not own.
    fn unlink(&mut self);
    fn write(&mut self, bytes: &[u8]) -> bool;
    /// Put the file on the disk, as one record under its name.
    fn persist(&mut self) -> bool;
}
