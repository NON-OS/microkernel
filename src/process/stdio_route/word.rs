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

//! The three routes of a process in the one byte its PCB keeps and a spawn
//! request carries: stdout in bits 0-1, stderr in 2-3, stdin in 4-5.

use super::types::*;

/// The routes of a process, as the spawn request gives them and its PCB keeps
/// them in one byte: stdout in bits 0-1, stderr in bits 2-3, stdin in
/// bits 4-5.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Routes {
    pub stdout: Route,
    pub stderr: ErrRoute,
    pub stdin: StdinRoute,
}

impl Routes {
    /// What every start but MkProcSpawn gets, and a request of zero.
    pub const DEFAULT: Routes =
        Routes { stdout: Route::Own, stderr: ErrRoute::Stdout, stdin: StdinRoute::Own };

    /// The routes in the reserved word of a spawn request. None when a bit
    /// outside the three fields is set, or the field of stdin holds a value not
    /// yet given a meaning: those are kept for later, so they must be zero.
    pub fn from_request(reserved: u32) -> Option<Routes> {
        if reserved & !(ROUTE_BITS | STDERR_BITS | STDIN_BITS) != 0 {
            return None;
        }
        let stdin = match (reserved & STDIN_BITS) >> STDIN_SHIFT {
            0 => StdinRoute::Own,
            1 => StdinRoute::Parent,
            _ => return None,
        };
        Some(Routes {
            stdout: Route::from_bits(reserved as u8),
            stderr: ErrRoute::from_bits(reserved as u8),
            stdin,
        })
    }

    /// The routes as stored, from their byte.
    pub fn from_bits(bits: u8) -> Routes {
        let stdin = if (bits as u32 & STDIN_BITS) >> STDIN_SHIFT == 1 {
            StdinRoute::Parent
        } else {
            StdinRoute::Own
        };
        Routes { stdout: Route::from_bits(bits), stderr: ErrRoute::from_bits(bits), stdin }
    }

    pub fn bits(self) -> u8 {
        let stdin = match self.stdin {
            StdinRoute::Own => 0,
            StdinRoute::Parent => 1u8 << STDIN_SHIFT,
        };
        self.stdout.bits() | self.stderr.bits() | stdin
    }
}
