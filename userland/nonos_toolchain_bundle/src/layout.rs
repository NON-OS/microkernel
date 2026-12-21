// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The fixed numbers of the layout, and the kind and mode of an entry.
//!
//! ```text
//!   header, 128 bytes  0..8 magic, 8..12 version, 12..16 entry count,
//!                      16..24 table length, 24..32 body length,
//!                      32..64 name, 64..128 zero
//!   entry, 320 bytes   0..256 path, 256..260 mode, 260..264 kind,
//!                      264..272 offset, 272..280 length,
//!                      280..312 part root, 312..320 zero
//!   chunk hashes       after the body, on the boundary, 32 bytes for
//!                      each 64 KiB of the body
//! ```

pub const MAGIC: [u8; 8] = *b"NONOSTC1";
pub const VERSION: u32 = 1;
pub const HEADER_LEN: usize = 128;
pub const ENTRY_LEN: usize = 320;
pub(crate) const PATH_LEN: usize = 256;
pub(crate) const BODY_AT: usize = 24;
pub(crate) const NAME_AT: usize = 32;
pub(crate) const NAME_LEN: usize = 32;
pub(crate) const MODE_AT: usize = 256;
pub(crate) const KIND_AT: usize = 260;
pub(crate) const OFFSET_AT: usize = 264;
pub(crate) const LEN_AT: usize = 272;
pub(crate) const ROOT_AT: usize = 280;
pub(crate) const ROOT_END: usize = 312;
/// The body is hashed in chunks of this size, from its first byte.
pub const CHUNK: u64 = 65_536;
pub const HASH_LEN: usize = 32;
/// Chunks a body may hold: 16 GiB, 8 MiB of hashes.
pub const MAX_CHUNKS: u64 = 262_144;
/// Payloads start on this boundary, the block of the disk, so a read of
/// one entry never shares a block with another.
pub const ALIGN: u64 = 4096;
/// Entries a table may hold: 20 MiB of table. The build holds each table
/// far below this, to the heap vfs keeps for mounted tables.
pub const MAX_ENTRIES: u32 = 65_536;

/// What an entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File,
    Directory,
    /// Another bundle, served under the same root; its name is the path.
    Part,
}

impl Kind {
    pub(crate) fn from_word(word: u32) -> Option<Kind> {
        match word {
            0 => Some(Kind::File),
            1 => Some(Kind::Directory),
            2 => Some(Kind::Part),
            _ => None,
        }
    }

    pub(crate) fn word(self) -> u32 {
        match self {
            Kind::File => 0,
            Kind::Directory => 1,
            Kind::Part => 2,
        }
    }
}

/// The mode of an entry, one of the three a toolchain needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// 0644, a file read and never run.
    Data,
    /// 0755, a program.
    Program,
    /// 040755, a directory.
    Directory,
}

impl Mode {
    pub(crate) fn from_word(word: u32) -> Option<Mode> {
        match word {
            0o644 => Some(Mode::Data),
            0o755 => Some(Mode::Program),
            0o40755 => Some(Mode::Directory),
            _ => None,
        }
    }

    #[must_use]
    /// The bits a stat reports.
    pub fn word(self) -> u32 {
        match self {
            Mode::Data => 0o644,
            Mode::Program => 0o755,
            Mode::Directory => 0o40755,
        }
    }
}
