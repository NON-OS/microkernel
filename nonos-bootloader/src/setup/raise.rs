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

//! The Hardened saved settings ask for. Pure, so the host proofs hold it.

use crate::menu::SecurityMode;

/// The mode this boot runs in: Standard becomes Hardened when the saved
/// settings ask for Hardened and nobody has decided in setup on this boot.
/// Every other mode, chosen at the menu, stays as chosen.
pub const fn raised(mode: SecurityMode, hardened: bool, asked: bool) -> SecurityMode {
    match mode {
        SecurityMode::Standard if hardened && !asked => SecurityMode::Hardened,
        other => other,
    }
}
