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

//! The ASC mailbox: the pair of FIFOs through which the application
//! processor and the RTKit exchange messages of a coprocessor (rtkit.rs). The
//! layout is that of the driver of Linux for `apple,asc-mailbox-v4`
//! (drivers/soc/apple/mailbox.c, torvalds/linux master): offsets from the
//! the window of mailbox as the device tree gives it, FULL and EMPTY in bits
//! 16 and 17 of the control register of each FIFO, a message posted by writing
//! its second word after its first, and a received one read first word
//! first. The ASC variant has no interrupt registers of its own. Pure over
//! `AscRegs`: tested and fuzzed against a model FIFO (userland/apple_proofs);
//! `asc_window.rs` is where it meets the machine.

use super::rtkit::{from_words, Message};

/// A register of the window of the mailbox. Only this file makes one: the six
/// below, each aligned to its width and inside WINDOW_LEN, so a window may
/// read and write any `AscReg` it is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AscReg(u64);

impl AscReg {
    pub const fn offset(self) -> u64 {
        self.0
    }
}

pub const A2I_CONTROL: AscReg = AscReg(0x110);
pub const I2A_CONTROL: AscReg = AscReg(0x114);
pub const A2I_SEND0: AscReg = AscReg(0x800);
pub const A2I_SEND1: AscReg = AscReg(0x808);
pub const I2A_RECV0: AscReg = AscReg(0x830);
pub const I2A_RECV1: AscReg = AscReg(0x838);
pub const CONTROL_FULL: u32 = 1 << 16;
pub const CONTROL_EMPTY: u32 = 1 << 17;
/// The least window a mailbox needs: through the last receive word.
pub const WINDOW_LEN: u64 = I2A_RECV1.0 + 8;
/// The message field of the second word (Linux `APPLE_MBOX_MSG1_MSG`, 31:0).
const MSG1: u64 = 0xffff_ffff;

/// The registers of a mailbox.
pub trait AscRegs {
    /// A control register (32 bits).
    fn read32(&self, r: AscReg) -> u32;
    /// A message word (64 bits).
    fn read64(&self, r: AscReg) -> u64;
    fn write64(&self, r: AscReg, value: u64);
    /// Order every write to memory the coprocessor reads before the next
    /// register write (Linux `dma_wmb` before a send).
    fn barrier(&self);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Received {
    Message(Message),
    /// Two words whose second names no endpoint: read and dropped.
    NotAMessage {
        payload: u64,
        second: u32,
    },
}

pub struct Mailbox<R: AscRegs> {
    regs: R,
}

impl<R: AscRegs> Mailbox<R> {
    pub const fn new(regs: R) -> Self {
        Self { regs }
    }

    /// Post `m` to the coprocessor, or say the FIFO toward it is full and
    /// write nothing.
    pub fn send(&self, m: Message) -> Result<(), Full> {
        if self.regs.read32(A2I_CONTROL) & CONTROL_FULL != 0 {
            return Err(Full);
        }
        self.regs.barrier();
        self.regs.write64(A2I_SEND0, m.payload);
        self.regs.write64(A2I_SEND1, u64::from(m.endpoint));
        Ok(())
    }

    /// The next message from the coprocessor, or None while its FIFO is
    /// empty.
    pub fn recv(&self) -> Option<Received> {
        if self.regs.read32(I2A_CONTROL) & CONTROL_EMPTY != 0 {
            return None;
        }
        let payload = self.regs.read64(I2A_RECV0);
        let second = (self.regs.read64(I2A_RECV1) & MSG1) as u32;
        Some(match from_words(payload, second) {
            Some(m) => Received::Message(m),
            None => Received::NotAMessage { payload, second },
        })
    }
}

/// The FIFO toward the coprocessor is full.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Full;
