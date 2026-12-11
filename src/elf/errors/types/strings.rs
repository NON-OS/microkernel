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

//! The number of each refusal, the discriminant that names it apart from any text:
//! the decisions of the loader compare numbers, and the words are those of display.rs.

use super::state::ElfError;

impl ElfError {
    /// 0 to 39, one per variant in declaration order; the payload of
    /// `UnsupportedRelocation` and `Other` does not change it.
    pub const fn code(&self) -> u8 {
        match self {
            Self::InvalidMagic => 0,
            Self::InvalidClass => 1,
            Self::InvalidEndian => 2,
            Self::InvalidVersion => 3,
            Self::InvalidMachine => 4,
            Self::InvalidType => 5,
            Self::InvalidHeaderSize => 6,
            Self::InvalidProgramHeaderSize => 7,
            Self::InvalidSectionHeaderSize => 8,
            Self::FileTooSmall => 9,
            Self::ProgramHeadersOutOfBounds => 10,
            Self::SectionHeadersOutOfBounds => 11,
            Self::SegmentDataOutOfBounds => 12,
            Self::MemoryAllocationFailed => 13,
            Self::MemoryMappingFailed => 14,
            Self::RelocationFailed => 15,
            Self::UnsupportedRelocation(_) => 16,
            Self::InterpreterNotFound => 17,
            Self::InterpreterInvalidUtf8 => 18,
            Self::TlsSectionError => 19,
            Self::DynamicSectionError => 20,
            Self::SymbolTableError => 21,
            Self::SymbolNotFound => 22,
            Self::StringTableError => 23,
            Self::StringTableOutOfBounds => 24,
            Self::UnknownFormat => 25,
            Self::NotInitialized => 26,
            Self::AddressOverflow => 27,
            Self::AlignmentError => 28,
            Self::InvalidIndex => 29,
            Self::InvalidHash => 30,
            Self::InvalidAddress => 31,
            Self::InvalidState => 32,
            Self::LibraryNotFound => 33,
            Self::LibraryAlreadyLoaded => 34,
            Self::CircularDependency => 35,
            Self::CacheFull => 36,
            Self::StackTooSmall => 37,
            Self::WXViolation => 38,
            Self::Other(_) => 39,
        }
    }
}
