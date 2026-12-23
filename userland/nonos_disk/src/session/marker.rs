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

//! The sector a fresh install writes over sector 0 first: the GUID of the
//! disk it is about to write, which no other disk holds, and zeros. With no
//! boot signature, firmware reads no MBR in it, so the wipe still leaves no
//! table. From the moment it lands until the protective MBR replaces it,
//! reading it back tells the disk written from a disk swapped in (the
//! install witness, `crate::install`). An install that stops leaves it
//! there: a scan calls such a disk unknown, and an install writes over it.

use super::ids::Ids;
use crate::sink::SECTOR_SIZE;

pub fn marker(ids: &Ids) -> [u8; SECTOR_SIZE] {
    let mut sector = [0u8; SECTOR_SIZE];
    sector[..16].copy_from_slice(&ids.disk.0);
    sector
}
