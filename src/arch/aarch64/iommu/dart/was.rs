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

//! What a stream did before the driver had its DART, by the phandle of the
//! DART: in words alone, as no physical address leaves the kernel.

use super::set::DartSet;
use super::unit_types::DartRegs;

/// What a stream did before the driver had the DART.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Was {
    Off,
    Translating,
    /// Past the DART: the device reached physical memory as it liked.
    Bypass,
    /// Firmware locked the DART: the driver never takes it.
    Locked,
}

impl Was {
    pub const fn text(self) -> &'static str {
        match self {
            Was::Off => "was off",
            Was::Translating => "was translating",
            Was::Bypass => "was bypass",
            Was::Locked => "locked",
        }
    }
}

/// What stream `sid` of the DART `phandle` did before the driver had it.
/// `untaken` holds the DARTs the driver never takes, which answer also where
/// no DART came into service. None for no such stream or DART, or one not
/// yet reset.
pub fn was_left<R: DartRegs + Copy>(
    set: Option<&DartSet<R>>,
    untaken: &[(u32, Was)],
    phandle: u32,
    sid: u8,
) -> Option<Was> {
    match untaken.iter().find(|(p, _)| *p == phandle) {
        Some(&(_, was)) => Some(was),
        None => set?.left(phandle)?.was(sid),
    }
}
