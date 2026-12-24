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

//! What an empty network list says: why the scan found nothing, in words,
//! from what the driver counted while it listened. The counts stay in the
//! line, as on a boot without serial they are the one sign of where the
//! receive path stops: nothing at all, frames but no network's, or
//! networks heard that did not reach the list.

use super::valbuf::ValBuf;
use crate::wifi::ScanStats;

pub fn empty_scan(b: &mut ValBuf, stats: ScanStats) {
    if stats.steps == 0 {
        b.push_str("No networks found");
        return;
    }
    b.push_str("No networks: ");
    if stats.raw == 0 {
        b.push_str("nothing heard on any channel");
    } else if stats.beacons == 0 {
        b.push_dec(stats.raw);
        b.push_str(" frames, none from a network");
    } else {
        b.push_dec(stats.beacons);
        b.push_str(" beacons, none could be listed");
    }
}
