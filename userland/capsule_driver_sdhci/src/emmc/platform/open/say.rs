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

//! Console lines about the host being opened and a refused DMA region.

use super::super::super::env::Log;
use super::super::super::error::EmmcError;
use super::super::super::pci::Kind;
use super::super::super::text::Line;
use super::super::discover::Found;
use super::super::env::SerialLog;

pub(super) fn say_host(log: &SerialLog, dev: &Found) {
    log.line(
        Line::new()
            .s(b"host ")
            .hex(dev.vendor as u64)
            .s(b":")
            .hex(dev.device as u64)
            .s(match dev.kind {
                Kind::IntelEmmc => b" (Intel eMMC)" as &[u8],
                Kind::Generic => b" (SDHCI)",
            })
            .as_bytes(),
    );
}

/// What the console says when the kernel will not give the card's DMA
/// memory: on a machine with too little free (ENOMEM, or a grant short of
/// it, which dma.rs counts the same) in plain words; otherwise the code the
/// kernel gave. Either way the card is not used and its host is let go.
const DMA_NO_MEMORY: &[u8] = b"the kernel refused the memory for the card's transfers; \
too little memory is free, so the card is not used";
const DMA_REFUSED: &[u8] = b"the kernel refused the card's DMA memory, so the card is not used";

const ENOMEM: i64 = -12;

pub(super) fn say_dma(log: &SerialLog, e: EmmcError) {
    let EmmcError::Broker(r) = e else { return };
    let mut line = Line::new();
    if r == ENOMEM {
        line.s(DMA_NO_MEMORY);
    } else {
        line.s(DMA_REFUSED).s(b" (error ").dec(r.unsigned_abs()).s(b")");
    }
    log.line(line.as_bytes());
}
