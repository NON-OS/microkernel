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

//! `Display` for `ElfError`, naming the relocation type for unsupported
//! relocations, and `From<&'static str>` into `ElfError::Other`.

use super::state::ElfError;

impl core::fmt::Display for ElfError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnsupportedRelocation(reloc_type) => {
                write!(f, "Unsupported relocation type: {}", reloc_type)
            }
            _ => f.write_str(self.as_str()),
        }
    }
}

impl ElfError {
    /// The refusal in words, for serial lines and `Display`.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Other(msg) => msg,
            _ => TEXT[self.code() as usize],
        }
    }
}

impl From<&'static str> for ElfError {
    fn from(value: &'static str) -> Self {
        ElfError::Other(value)
    }
}

/// The words for each `code`, in its order; `Other` carries its own.
const TEXT: [&str; 40] = [
    "Invalid ELF magic number",
    "Invalid ELF class (not 64-bit)",
    "Invalid ELF endianness (not little-endian)",
    "Invalid ELF version",
    "ELF machine type is not this architecture",
    "Invalid ELF type (not EXEC or DYN)",
    "Invalid ELF header size",
    "Invalid ELF program header entry size",
    "Invalid ELF section header entry size",
    "ELF file too small",
    "Program headers out of bounds",
    "Section headers out of bounds",
    "Segment data out of bounds",
    "Memory allocation failed",
    "Memory mapping failed",
    "Relocation processing failed",
    "Unsupported relocation type",
    "Interpreter not found",
    "Interpreter path not valid UTF-8",
    "TLS section error",
    "Dynamic section error",
    "Symbol table error",
    "Symbol not found",
    "String table error",
    "String table offset out of bounds",
    "Unknown ELF format",
    "ELF loader not initialized",
    "Address overflow",
    "Alignment requirements not met",
    "Invalid index",
    "Invalid hash table",
    "Invalid address",
    "Invalid state",
    "Library not found",
    "Library already loaded",
    "Circular dependency detected",
    "Image cache full",
    "Stack size too small",
    "Segment requested both writable and executable permissions",
    "",
];
