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

//! What the power domains are read into, a line of the report each.

/// The first stage writes at most 12 for each of six devices.
pub const MAX_DOMAINS: usize = 72;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Domain {
    /// The device it is behind.
    pub device: [u8; 16],
    /// Its name, or why nothing is known of that device.
    pub name: [u8; 16],
    /// Its register. None for a device nothing is known of.
    pub reg: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Power {
    pub domains: [Domain; MAX_DOMAINS],
    pub count: usize,
}

impl Power {
    pub const NONE: Self = Self {
        domains: [Domain { device: [0; 16], name: [0; 16], reg: None }; MAX_DOMAINS],
        count: 0,
    };
}
