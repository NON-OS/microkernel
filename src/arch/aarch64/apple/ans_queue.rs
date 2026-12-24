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

//! The two rings of the ANS, and what they complete (ans_send.rs sends). A
//! completion is taken by its phase; its tag must be out on that ring, and
//! is free again only once the NVMMU has dropped its TCB. The order, and the
//! completion doorbell rung before another command can start, are those of
//! AsahiLinux/linux at 8488d50bbc52, drivers/nvme/host/apple.c
//! (`apple_nvme_handle_cqe`, `apple_nvme_submit_cmd_t8103`). The TCB is then
//! cleared in memory too, so none names a buffer that has gone back.
//!
//! Anything else the controller says is a fault, and so is a command past
//! its deadline: the rings then take and complete nothing, and the buffers
//! still out come back only for a `Stopped`, made once the controller is
//! seen to be off. Pure over `AnsPort`.

use super::ans_command::{Buffer, IO_DEPTH};
use super::ans_cursor::Cursor;
use super::ans_entry::TCB_BYTES;
pub use super::ans_queue_types::*;
use super::ans_regs::*;
use super::ans_tags::{Ring, Tags};

pub struct Queues {
    pub(super) at: Rings,
    pub(super) tags: Tags,
    admin: Cursor,
    io: Cursor,
    pub(super) fault: Option<Fault>,
    /// Completions taken since a command went past its deadline.
    behind: usize,
}

impl Queues {
    pub fn new(at: Rings) -> Self {
        let (admin, io) = (Cursor::new(ADMIN_DEPTH), Cursor::new(IO_DEPTH));
        Queues { at, tags: Tags::default(), admin, io, fault: None, behind: 0 }
    }

    pub fn out(&self) -> usize {
        self.tags.count()
    }

    /// The next completion, if one is there. A fault is said again on every
    /// later call.
    pub fn poll<P: AnsPort>(&mut self, p: &P, now: u64) -> Result<Option<Done>, Fault> {
        if let Some(f) = self.fault {
            return Err(f);
        }
        let r = self.next(p, now);
        self.fault = r.as_ref().err().copied();
        r
    }

    fn next<P: AnsPort>(&mut self, p: &P, now: u64) -> Result<Option<Done>, Fault> {
        // A completion may be waiting behind others, never behind more than
        // there are tags.
        let late = self.tags.overdue(now);
        self.behind = if late.is_some() { self.behind + 1 } else { 0 };
        if let Some(tag) = late.filter(|_| self.behind > TAGS) {
            return Err(Fault::Timeout(tag));
        }
        for ring in [Ring::Io, Ring::Admin] {
            if let Some(done) = self.take(p, ring)? {
                return Ok(Some(done));
            }
        }
        late.map_or(Ok(None), |tag| Err(Fault::Timeout(tag)))
    }

    fn take<P: AnsPort>(&mut self, p: &P, ring: Ring) -> Result<Option<Done>, Fault> {
        let (at, cursor, bell) = match ring {
            Ring::Admin => (&self.at.admin, &mut self.admin, ACQ_DB),
            Ring::Io => (&self.at.io, &mut self.io, IOCQ_DB),
        };
        let Some(c) = cursor.read(p, at.completions) else { return Ok(None) };
        let tag = u8::try_from(c.id).ok().filter(|&t| usize::from(t) < TAGS);
        let tag = tag.ok_or(Fault::TagRange(c.id))?;
        if self.tags.ring(tag) != Some(ring) {
            return Err(Fault::NotOut(tag));
        }
        p.write32(TCB_INVAL, u32::from(tag));
        if p.read32(TCB_STAT) != 0 {
            return Err(Fault::Invalidate(tag));
        }
        p.store(at.tcb(tag), &[0; TCB_BYTES]);
        p.publish();
        cursor.advance();
        p.write32(bell, u32::from(cursor.head()));
        let buffer = self.tags.release(tag);
        Ok(Some(Done { ring, tag, status: c.status >> 1, result: c.result, buffer }))
    }

    /// A buffer of a command that never completed, once the controller is off.
    pub fn take_back(&mut self, _off: &Stopped) -> Option<Buffer> {
        self.fault.get_or_insert(Fault::Off);
        self.tags.drain()
    }
}
