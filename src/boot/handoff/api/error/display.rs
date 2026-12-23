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

//! `Display` for `HandoffError`: spells out expected and received values
//! for version, size and memory map entry mismatches and the framebuffer
//! reason, and the fixed message otherwise.

use super::handoff_error::HandoffError;

impl core::fmt::Display for HandoffError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::VersionMismatch { expected, got } => {
                write!(f, "Handoff version mismatch: expected {}, got {}", expected, got)
            }
            Self::SizeMismatch { expected, got } => {
                write!(f, "Handoff size mismatch: expected {}, got {}", expected, got)
            }
            Self::MemoryMapEntrySize { expected, got } => {
                write!(f, "Memory map entry size mismatch: expected {}, got {}", expected, got)
            }
            Self::FramebufferGeometry { reason } => {
                write!(f, "Framebuffer geometry rejected: {}", reason.as_str())
            }
            Self::DmaRecord { refusal } => {
                write!(f, "DMA hand-off refused: {}", refusal.as_str())
            }
            _ => write!(f, "{}", self.as_str()),
        }
    }
}
