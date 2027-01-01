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

//! The protocol of the SMC over its RTKit endpoint 0x20, as Asahi Linux speaks
//! it (AsahiLinux/linux at 201be96, drivers/mfd/macsmc.c): the SMC holds
//! the keys of the machine (battery, lid, power button, power off), each a
//! four-character name. A message is the command in bits 7:0, an id in
//! 15:12, a size in 23:16, a write size in 31:24 and data in 63:32. The
//! SMC answers INITIALIZE with the address of its shared buffer, which must
//! lie wholly in its SRAM window; values over four bytes pass through it.
//!
//! One command is out at a time, and an answer counts only if it carries
//! the id of that command; a result other than 0 is a refusal. Notifications
//! are told apart by their command. A value of four bytes or less comes in
//! the answer itself (macsmc.c at 8488d50bbc52, `apple_smc_rw_locked`), so an
//! SMC whose shared buffer is at an address no window is known for still
//! gives those: `without_buffer` takes nothing else. Pure: the caller moves
//! the messages and the bytes of the shared buffer.

use super::smc_region::in_its_page;
pub use super::smc_types::*;

pub struct Smc {
    /// The SRAM window, as the SMC addresses it: (start, length); None when
    /// it is not known.
    sram: Option<(u64, u64)>,
    /// Keys may be written.
    writes: bool,
    ready: bool,
    id: u8,
    waiting: bool,
}

impl Smc {
    pub const fn new(sram: (u64, u64)) -> Self {
        Smc { sram: Some(sram), writes: true, ready: false, id: 0, waiting: false }
    }

    /// An SMC whose shared buffer cannot be reached.
    pub const fn without_buffer() -> Self {
        Smc { sram: None, writes: false, ready: false, id: 0, waiting: false }
    }

    /// An SMC whose keys are read and described, and none written: what each
    /// key does on the machine is not shown, and a write acts on it.
    pub const fn only_read(sram: (u64, u64)) -> Self {
        Smc { sram: Some(sram), writes: false, ready: false, id: 0, waiting: false }
    }

    const fn has_buffer(&self) -> bool {
        self.sram.is_some()
    }

    pub const fn initialize() -> u64 {
        encode(MSG_INITIALIZE, 0, 0, 0, 0)
    }

    /// A command, given a fresh id; refused while another is out.
    pub fn command(
        &mut self,
        cmd: u8,
        size: usize,
        wsize: usize,
        data: u32,
    ) -> Result<u64, SmcError> {
        if !self.ready {
            return Err(SmcError::NotReady);
        }
        if self.waiting {
            return Err(SmcError::Busy);
        }
        if size > SIZE_MAX || wsize > SIZE_MAX {
            return Err(SmcError::Size);
        }
        if !self.has_buffer() && (cmd != MSG_READ_KEY || size > INLINE_MAX) {
            return Err(SmcError::NoBuffer);
        }
        if !self.writes && !matches!(cmd, MSG_READ_KEY | MSG_GET_KEY_INFO) {
            return Err(SmcError::ReadOnly);
        }
        self.id = (self.id + 1) & 0xf;
        self.waiting = true;
        Ok(encode(cmd, self.id, size as u8, wsize as u8, data))
    }

    /// Read `size` bytes of `key`: a read, written into nothing first.
    pub fn read_key(&mut self, key: u32, size: usize) -> Result<u64, SmcError> {
        if size == 0 {
            return Err(SmcError::Size);
        }
        self.command(MSG_READ_KEY, size, 0, key)
    }

    /// Ask the size, type and flags of `key`, `INFO_LEN` bytes in the
    /// shared buffer once answered.
    pub fn key_info(&mut self, key: u32) -> Result<u64, SmcError> {
        self.command(MSG_GET_KEY_INFO, 0, 0, key)
    }

    /// Write `size` bytes, already in the shared buffer, to `key`: the
    /// SMC takes the length of a write in the size field and 0 as the write size.
    pub fn write_key(&mut self, key: u32, size: usize) -> Result<u64, SmcError> {
        if size == 0 {
            return Err(SmcError::Size);
        }
        self.command(MSG_WRITE_KEY, size, 0, key)
    }

    /// The outstanding command timed out: the next one may go.
    pub fn timed_out(&mut self) {
        self.waiting = false;
    }

    /// One message from the endpoint of the SMC.
    pub fn inbound(&mut self, msg: u64) -> Result<Inbound, SmcError> {
        if !self.ready {
            let Some((start, len)) = self.sram else {
                self.ready = true;
                return Ok(Inbound::Unplaced);
            };
            if !self.writes && !in_its_page(msg, start, len) {
                // What needs no buffer still works.
                (self.sram, self.ready) = (None, true);
                return Ok(Inbound::Unplaced);
            }
            let end = msg.checked_add(SHMEM_SIZE).ok_or(SmcError::Shmem(msg))?;
            if msg < start || end > start.saturating_add(len) {
                return Err(SmcError::Shmem(msg));
            }
            self.ready = true;
            return Ok(Inbound::Ready { shmem_offset: msg - start });
        }
        if msg as u8 == MSG_NOTIFICATION {
            return Ok(Inbound::Notification((msg >> 32) as u32));
        }
        if !self.waiting || ((msg >> 12) & 0xf) as u8 != self.id {
            return Ok(Inbound::Stray);
        }
        self.waiting = false;
        match msg as u8 {
            0 => Ok(Inbound::Answer { size: (msg >> 16) as u8, data: (msg >> 32) as u32 }),
            r => Err(SmcError::Refused(r)),
        }
    }
}
