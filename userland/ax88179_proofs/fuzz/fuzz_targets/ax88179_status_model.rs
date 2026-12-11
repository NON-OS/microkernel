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

//! The documented reading of the link report of the AX88179 and of the watch
//! over it (ax/status.rs and ax/watch.rs as they state it, after Linux
//! v6.12) that ax88179_status holds the driver to.

/// The report length, and the bit of its first little-endian word that
/// says link.
const REPORT: usize = 8;
const LINK: u32 = 1 << 16;
/// PHY status register the link bit of 11h.
const PHY_LINK: u16 = 1 << 10;

/// The link a report gives: none from one shorter than a report.
pub fn hint(n: &[u8]) -> Option<bool> {
    let w = n.get(..4).filter(|_| n.len() >= REPORT)?;
    Some(u32::from_le_bytes(w.try_into().unwrap()) & LINK != 0)
}

/// The status endpoint taken, when USB allows its packet size, and what
/// one look at it arms: one packet, at least a byte, never past a report.
pub fn armed_for(raw: u16) -> Option<usize> {
    let size = raw & 0x07FF;
    let sound = raw >> 13 == 0 && (raw >> 11) & 3 != 3 && (1..=1024).contains(&size);
    sound.then(|| usize::from(raw).clamp(1, REPORT))
}

/// The watch as documented: a look every 8 ticks while the link is up and
/// every 2 while it is down; the PHY read on a look while down, with no
/// status endpoint, on one look in 16 of 8 ticks, or when a report says
/// down; the link then set from the PHY.
pub struct Watch {
    pub looks: u32,
    pub link: bool,
    pub bad: u32,
}

impl Watch {
    /// Ticks until the next look, that one included.
    pub fn to_look(&self) -> u32 {
        let every = if self.link { 8 } else { 2 };
        every - self.looks % every
    }

    /// The look that tick `self.looks` makes, given the report read, if
    /// any: whether it reads the PHY.
    pub fn look(&mut self, report: Option<&[u8]>, status: bool) -> bool {
        let said = report.map(hint);
        if said == Some(None) {
            self.bad += 1;
        }
        let sure = (self.looks / 8).is_multiple_of(16);
        !self.link || !status || sure || said == Some(Some(false))
    }

    /// The PHY read gave `phy`, or failed.
    pub fn phy(&mut self, phy: Option<u16>) {
        if let Some(phy) = phy {
            self.link = phy & PHY_LINK != 0;
        }
    }
}
