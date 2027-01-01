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

//! A DockChannel (`dockchannel,t8002`): the byte FIFOs the keyboard and
//! the coprocessor of trackpad (MTP) speaks HID over. The layout is that of
//! The driver of Asahi Linux (AsahiLinux/linux at 201be96,
//! drivers/soc/apple/dockchannel.c): a config window holding the two
//! interrupt thresholds and a data window holding the FIFOs. A word goes in
//! through TX32 and a lone byte through TX8; a word comes out of RX32, and a
//! lone byte out of RX8 in bits 15:8. Polled: `send` and `recv` move what
//! the FIFOs take or hold now and say how much, never waiting.
//!
//! The counts the FIFOs report are not trusted past the size of the FIFO, which
//! the device tree gives (`apple,fifo-size`), nor past the buffer of the caller.

/// A register: which window, and the offset in it. Only this file makes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChanReg {
    pub data: bool,
    pub offset: u64,
}

const fn config(offset: u64) -> ChanReg {
    ChanReg { data: false, offset }
}

const fn data(offset: u64) -> ChanReg {
    ChanReg { data: true, offset }
}

pub const CONFIG_TX_THRESH: ChanReg = config(0x0);
pub const CONFIG_RX_THRESH: ChanReg = config(0x4);
pub const DATA_TX8: ChanReg = data(0x4);
pub const DATA_TX32: ChanReg = data(0x10);
pub const DATA_TX_FREE: ChanReg = data(0x14);
pub const DATA_RX8: ChanReg = data(0x1c);
pub const DATA_RX32: ChanReg = data(0x28);
pub const DATA_RX_COUNT: ChanReg = data(0x2c);
/// The bits of the two counts macOS 26.7.3 (25G342) takes as the count on the
/// M5. The others are not read.
const TX_FREE_MASK: u32 = 0xfff;
const RX_COUNT_MASK: u32 = 0xffff;
/// Bytes of each window the registers lie in.
pub const CONFIG_LEN: u64 = 0x8;
pub const DATA_LEN: u64 = 0x30;

pub trait ChannelRegs {
    fn read32(&self, r: ChanReg) -> u32;
    fn write32(&self, r: ChanReg, value: u32);
    fn write8(&self, r: ChanReg, value: u8);
}

pub struct Channel<R: ChannelRegs> {
    regs: R,
    fifo: usize,
}

impl<R: ChannelRegs> Channel<R> {
    /// None for a FIFO of no bytes.
    pub fn new(regs: R, fifo_size: u32) -> Option<Self> {
        let fifo = usize::try_from(fifo_size).ok().filter(|&f| f > 0)?;
        Some(Self { regs, fifo })
    }

    fn count(&self, r: ChanReg, mask: u32, want: usize) -> usize {
        ((self.regs.read32(r) & mask) as usize).min(self.fifo).min(want)
    }

    /// Put as much of `buf` in the FIFO toward the coprocessor as it has
    /// room for; how many bytes went. With no room, the TX interrupt is
    /// armed for when half the FIFO, or all that is left, is free.
    pub fn send(&self, buf: &[u8]) -> usize {
        let n = self.count(DATA_TX_FREE, TX_FREE_MASK, buf.len());
        if n == 0 && !buf.is_empty() {
            self.regs.write32(CONFIG_TX_THRESH, self.threshold(buf.len()));
        }
        let (words, bytes) = buf[..n].split_at(n - n % 4);
        for w in words.chunks_exact(4) {
            self.regs.write32(DATA_TX32, u32::from_le_bytes([w[0], w[1], w[2], w[3]]));
        }
        for &b in bytes {
            self.regs.write8(DATA_TX8, b);
        }
        n
    }

    /// Fill as much of `buf` as the FIFO from the coprocessor holds now;
    /// how many bytes came. With none, the RX interrupt is armed for when
    /// half the FIFO, or all that is wanted, is there.
    pub fn recv(&self, buf: &mut [u8]) -> usize {
        let n = self.count(DATA_RX_COUNT, RX_COUNT_MASK, buf.len());
        if n == 0 && !buf.is_empty() {
            self.regs.write32(CONFIG_RX_THRESH, self.threshold(buf.len()));
        }
        let (words, bytes) = buf[..n].split_at_mut(n - n % 4);
        for w in words.chunks_exact_mut(4) {
            w.copy_from_slice(&self.regs.read32(DATA_RX32).to_le_bytes());
        }
        for b in bytes {
            *b = (self.regs.read32(DATA_RX8) >> 8) as u8;
        }
        n
    }

    fn threshold(&self, left: usize) -> u32 {
        (self.fifo / 2).min(left) as u32
    }
}
