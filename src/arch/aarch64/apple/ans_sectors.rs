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

//! The SSD as 512-byte sectors, the unit of the block layer, and only to be
//! read. The ANS reads blocks of 4096 bytes, one or two at a time, into
//! memory of its own; what was asked for is copied out of them. Up to SLOTS
//! reads are out at once and each call waits for its own.
//!
//! A read that fails leaves the controller running. A fault of the rings or
//! of RTKit, or a read past its time, takes it down for good (ans_live.rs),
//! and the memory goes back only if every read out is known to be over.

use super::aic::Regs;
use super::ans_buffer::{Buffer, PAGE, TRANSFER_MAX};
use super::ans_regs::AnsPort;
use super::ans_sectors_types::*;
use super::ans_start::{Ans, Phase, Why, TURNS_MAX};
use super::asc_mailbox::AscRegs;
use super::coproc_memory_types::DmaFrames;

pub struct Sectors<P: AnsPort, M: AscRegs + Clone, S: Regs, F: DmaFrames> {
    ans: Ans<P, M, S, F>,
    /// The memory reads fill, SLOTS times TRANSFER_MAX, while it is live.
    memory: Option<u64>,
    /// The read each slot of it is out for.
    out: [Option<Part>; SLOTS],
}

impl<P: AnsPort, M: AscRegs + Clone, S: Regs, F: DmaFrames> Sectors<P, M, S, F> {
    pub fn new(ans: Ans<P, M, S, F>) -> Self {
        Sectors { ans, memory: None, out: [const { None }; SLOTS] }
    }

    /// Start the controller and wait until it can be read. `clock` counts
    /// milliseconds here and below. On an error it is down.
    pub fn start(&mut self, mut clock: impl FnMut() -> u64) -> Result<(), StartError> {
        if self.settle(&mut clock) == Phase::Down {
            return Err(StartError::Down(self.why()));
        }
        if self.memory.is_none() {
            self.memory = self.ans.memory.frames.take(MEMORY_BYTES);
        }
        if self.memory.is_none() {
            self.stop(clock);
            return Err(StartError::NoMemory);
        }
        Ok(())
    }

    /// Start it again after a `stop` that gave everything back, as a wake
    /// does.
    pub fn start_again(&mut self, mut clock: impl FnMut() -> u64) -> Result<(), StartError> {
        if !self.ans.clean() {
            return Err(StartError::Down(self.why()));
        }
        if !self.ans.again(clock()) {
            return Err(StartError::NoMemory);
        }
        self.start(clock)
    }

    /// The sectors of namespace 1. None before the start and once it is down.
    pub fn sectors(&self) -> Option<u64> {
        self.ans.namespace().map(|n| n.blocks() * PER_BLOCK)
    }

    pub fn controller(&self) -> &Ans<P, M, S, F> {
        &self.ans
    }

    /// Fill `to` from sector `sector` on. On an error `to` holds nothing that
    /// was asked for.
    pub fn read(
        &mut self,
        sector: u64,
        to: &mut [u8],
        mut clock: impl FnMut() -> u64,
    ) -> Result<(), ReadError> {
        let sectors = self.sectors().ok_or(ReadError::Down(self.why()))?;
        if to.is_empty() || !to.len().is_multiple_of(SECTOR) {
            return Err(ReadError::Length);
        }
        let end = sector.checked_add((to.len() / SECTOR) as u64);
        if end.is_none_or(|end| end > sectors) {
            return Err(ReadError::Beyond);
        }
        let (mut sent, mut turns, mut failed) = (0, 0, None);
        loop {
            while let (None, true, Some(slot)) = (failed, sent < to.len(), self.free()) {
                match self.send(slot, sector, sent, to.len(), clock()) {
                    Ok(len) => sent += len,
                    Err(why) => return Err(self.down(why, &mut clock)),
                }
            }
            if self.out.iter().all(Option::is_none) {
                return failed.map_or(Ok(()), |status| Err(ReadError::Media(status)));
            }
            match self.ans.poll(clock()) {
                Ok(Some(done)) => {
                    turns = 0;
                    let Some(part) = self.finished(done.tag) else { continue };
                    if done.status != 0 {
                        failed = failed.or(Some(done.status));
                    } else {
                        self.ans.port.load(part.from, &mut to[part.at..part.at + part.len]);
                    }
                }
                Ok(None) if turns < TURNS_MAX => {
                    turns += 1;
                    core::hint::spin_loop();
                }
                Ok(None) => {
                    self.stop(clock);
                    return Err(ReadError::Stalled);
                }
                Err(why) => return Err(self.down(why, &mut clock)),
            }
        }
    }

    /// Hear what the coprocessor says while nothing is read.
    pub fn idle(&mut self, mut clock: impl FnMut() -> u64) -> Result<(), Why> {
        match self.ans.poll(clock()) {
            Err(why) => {
                self.down(why, &mut clock);
                Err(why)
            }
            Ok(_) => Ok(()),
        }
    }

    /// Stop it and give back what nothing can reach. True when that was all.
    pub fn stop(&mut self, mut clock: impl FnMut() -> u64) -> bool {
        self.ans.stop(clock());
        self.settle(&mut clock);
        let (out, mut back) = (self.out.iter().flatten().count(), 0);
        while self.ans.take_back().is_some() {
            back += 1;
        }
        if out == back {
            self.out = [const { None }; SLOTS];
            if let Some(pa) = self.memory.take() {
                self.ans.memory.frames.give_back(pa, MEMORY_BYTES);
            }
        }
        out == back && self.ans.clean()
    }

    fn why(&self) -> Why {
        self.ans.ended().map_or(Why::Asked, |e| e.why)
    }

    /// Every step of a start or a stop ends by itself (ans_start.rs).
    fn settle(&mut self, clock: &mut impl FnMut() -> u64) -> Phase {
        loop {
            match self.ans.advance(clock()) {
                end @ (Phase::Live | Phase::Down) => return end,
                Phase::Up(_) | Phase::Undoing(_) => core::hint::spin_loop(),
            }
        }
    }

    fn down(&mut self, why: Why, clock: &mut impl FnMut() -> u64) -> ReadError {
        self.stop(clock);
        ReadError::Down(why)
    }

    fn free(&self) -> Option<usize> {
        self.out.iter().position(Option::is_none)
    }

    fn finished(&mut self, tag: u8) -> Option<Part> {
        self.out.iter_mut().find_map(|o| o.take_if(|p| p.tag == tag))
    }

    /// Send the read of what comes at byte `at` of `want`, as much of it as a
    /// slot holds. How many bytes of it that is.
    fn send(
        &mut self,
        slot: usize,
        sector: u64,
        at: usize,
        want: usize,
        now: u64,
    ) -> Result<usize, Why> {
        let first = sector + (at / SECTOR) as u64;
        let skip = (first % PER_BLOCK) as usize * SECTOR;
        let len = (want - at).min(TRANSFER_MAX as usize - skip);
        let bytes = (skip + len).next_multiple_of(PAGE as usize);
        let memory = self.memory.ok_or(Why::Asked)?;
        let pa = memory + slot as u64 * TRANSFER_MAX;
        // A drive that says it is done and wrote nothing then gives zeros, not
        // what an earlier read left here.
        self.ans.port.store(pa, &ZEROS[..bytes]);
        // SAFETY: `pa` is a slot of memory this alone holds, and no read is out
        // for it. `out` says so until its command is over, and the memory is
        // given back only once no command is out.
        let buffer = unsafe { Buffer::new(pa, bytes as u64) }.ok_or(Why::Asked)?;
        let n = self.ans.namespace().ok_or(Why::Asked)?;
        let read = n.read(first / PER_BLOCK, buffer);
        let read = read.map_err(|(why, _)| Why::Send(why.into()))?;
        let due = now.saturating_add(READ_MS);
        let tag = self.ans.submit(read, due).map_err(|(why, _)| Why::Send(why))?;
        self.out[slot] = Some(Part { tag, from: pa + skip as u64, at, len });
        Ok(len)
    }
}
