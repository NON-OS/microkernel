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

//! A USB audio device neither this driver nor driver.usb_mic0 can use:
//! it names an audio interface, but no configuration has a setting of
//! 48 kHz 16-bit PCM either can stream (find.rs). Malformed descriptors
//! read the same way: the walk ends at the first that does not fit.

use nonos_usbnet::desc::walk;

use super::alt::{CLASS_AUDIO, INTERFACE};
use super::find::find;

/// The log line for such a device; the scanner leaves it as not its own.
pub const UNPLAYABLE: &[u8] =
    b"an audio device, but it offers no 48 kHz 16-bit stream this system can play or record; it is not used";

pub fn unplayable<C: AsRef<[u8]>>(configs: &[C]) -> bool {
    let audio =
        |c: &[u8]| walk(c).any(|d| d[1] == INTERFACE && d.len() >= 9 && d[5] == CLASS_AUDIO);
    configs.iter().any(|c| audio(c.as_ref()))
        && configs
            .iter()
            .all(|c| find(c.as_ref(), true).is_none() && find(c.as_ref(), false).is_none())
}
