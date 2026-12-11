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

//! The documented OP_RX_BATCH that rtl8169_rx_batch holds the driver to:
//! the ring read as rx/recv_one.rs states it, gathered as rx/batch.rs does,
//! and the numbered batches and owed error of the handler.

use super::*;

/// A descriptor the part writes: `b[2]` bit 7 takes the raw word, any other
/// a whole frame (FS and LS, the ownership of the part given up) of a length near
/// the bounds that matter.
pub fn opts(b: &[u8]) -> u32 {
    let raw = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    if b[2] & 0x80 != 0 {
        return raw;
    }
    let len = u32::from(u16::from_le_bytes([b[0], b[1]])) % (MAX_ETHERNET_FRAME as u32 + 16);
    DESC_FS | DESC_LS | len | if b[3] & 1 != 0 { DESC_RX_RES } else { 0 }
}

/// The frames a gather took, in ring order, and whether an error ended it.
pub type Gathered = (Vec<Vec<u8>>, bool);

/// What one gather owes, from the ring as the part left it, moving `cur`
/// past every slot it reads.
pub fn gathered(ring: &[u32], slots: &[u8], cur: &mut usize, rer: bool) -> Gathered {
    let mut frames: Vec<Vec<u8>> = Vec::new();
    if rer {
        return (frames, true);
    }
    let used = |f: &Vec<Vec<u8>>| 4 + f.iter().map(|f| 4 + f.len()).sum::<usize>();
    while frames.len() < BATCH_MAX_FRAMES
        && used(&frames) + 4 + MAX_ETHERNET_FRAME <= BATCH_MAX_BYTES
    {
        let o = ring[*cur];
        if o & DESC_OWN != 0 {
            break;
        }
        let len = (o & DESC_LEN_MASK) as usize;
        let whole = o & (DESC_FS | DESC_LS) == DESC_FS | DESC_LS && o & DESC_RX_RES == 0;
        let fits = len > 4 && len <= BUFFER_SIZE && len - 4 <= MAX_ETHERNET_FRAME;
        let at = *cur * BUFFER_SIZE;
        *cur = (*cur + 1) % RX_DESC_COUNT;
        if !(whole && fits) {
            return (frames, true);
        }
        frames.push(slots[at..at + len - 4].to_vec());
    }
    (frames, false)
}

/// The state of the handler as documented: the batch last handed out, to whom
/// and under which number, and an error still owed.
#[derive(Default)]
pub struct Handler {
    pub kept: Option<(u32, u32, Vec<Vec<u8>>)>,
    pub owed: bool,
}

/// What a reply must be: a status, then the frames of the batch when it is 0.
#[derive(Debug, PartialEq)]
pub enum Reply {
    Status(i32),
    Batch(Vec<Vec<u8>>),
}

impl Handler {
    /// The reply owed to `s` asking with `body`; `gather` reads the ring.
    pub fn answer(&mut self, s: u32, body: &[u8], gather: impl FnOnce() -> Gathered) -> Reply {
        if body.is_empty() {
            return Reply::Batch(Vec::new());
        }
        let Ok(seq) = <[u8; 4]>::try_from(body).map(u32::from_le_bytes) else {
            return Reply::Status(E_INVAL);
        };
        if let Some((_, _, frames)) = self.kept.as_ref().filter(|k| (k.0, k.1) == (s, seq)) {
            return Reply::Batch(frames.clone());
        }
        self.kept = None;
        if std::mem::take(&mut self.owed) {
            return Reply::Status(E_IO);
        }
        match gather() {
            (frames, error) if !frames.is_empty() => {
                (self.owed, self.kept) = (error, Some((s, seq, frames.clone())));
                Reply::Batch(frames)
            }
            (_, true) => Reply::Status(E_IO),
            _ => Reply::Status(E_AGAIN),
        }
    }
}
