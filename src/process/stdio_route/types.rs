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

//! The routes a spawn names for a child stdout, stderr and stdin, the
//! bits each takes in the route word of the spawn, and the word read back.

/// Where the stdout of one process goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    Own,
    Pipe,
    Parent,
    Null,
}

/// The spawn request bits that carry the route of stdout.
pub const ROUTE_BITS: u32 = 0x3;
/// The spawn request bits that carry the route of the stderr.
pub const STDERR_SHIFT: u32 = 2;
pub const STDERR_BITS: u32 = 0x3 << STDERR_SHIFT;
/// The spawn request bits that carry the route of stdin.
pub const STDIN_SHIFT: u32 = 4;
pub const STDIN_BITS: u32 = 0x3 << STDIN_SHIFT;

/// Links a write may follow up through parents before it is refused.
/// Spawn depth is bounded well below this (child_bounds.rs).
pub const MAX_HOPS: usize = 32;

/// Where the stderr of one process goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrRoute {
    Stdout,
    Pipe,
    Parent,
    Null,
}

/// Where the stdin of one process comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StdinRoute {
    Own,
    Parent,
}

impl ErrRoute {
    /// The route as stored, from its two bits of the routes byte.
    pub fn from_bits(bits: u8) -> ErrRoute {
        match (bits as u32 & STDERR_BITS) >> STDERR_SHIFT {
            0 => ErrRoute::Stdout,
            1 => ErrRoute::Pipe,
            2 => ErrRoute::Parent,
            _ => ErrRoute::Null,
        }
    }

    /// Its two bits, in place in the routes byte.
    pub fn bits(self) -> u8 {
        let v = match self {
            ErrRoute::Stdout => 0u8,
            ErrRoute::Pipe => 1,
            ErrRoute::Parent => 2,
            ErrRoute::Null => 3,
        };
        v << STDERR_SHIFT
    }
}

impl Route {
    /// The route as stored, from its two bits.
    pub fn from_bits(bits: u8) -> Route {
        match bits & ROUTE_BITS as u8 {
            0 => Route::Own,
            1 => Route::Pipe,
            2 => Route::Parent,
            _ => Route::Null,
        }
    }

    pub fn bits(self) -> u8 {
        match self {
            Route::Own => 0,
            Route::Pipe => 1,
            Route::Parent => 2,
            Route::Null => 3,
        }
    }
}
