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

//! Sending on the rings of the ANS (ans_queue.rs): the TCB of a command, then
//! the command, each at the index of its tag, then the tag in the doorbell of
//! the ring, as AsahiLinux/linux at 8488d50bbc52, drivers/nvme/host/apple.c
//! does (`apple_nvme_submit_cmd_t8103`). The namespace is asked here, last.

use super::ans_command::{Admin, Read};
use super::ans_entry::{EntryOf, SQE_BYTES};
use super::ans_namespace::Namespace;
use super::ans_queue::{Queues, SendError};
use super::ans_regs::{AnsPort, LINEAR_ASQ_DB, LINEAR_IOSQ_DB};
use super::ans_tags::Ring;

impl Queues {
    pub fn admin<P: AnsPort>(&mut self, p: &P, c: Admin, due: u64) -> Result<u8, SendError> {
        let tag = self.tag(Ring::Admin)?;
        self.send(p, Ring::Admin, tag, c.entry());
        self.tags.put(tag, Ring::Admin, due, None);
        Ok(tag)
    }

    /// Send a read if the namespace admits it now; it comes back when not sent.
    pub fn submit<P: AnsPort>(
        &mut self,
        p: &P,
        namespace: &Namespace,
        c: Read,
        due: u64,
    ) -> Result<u8, (SendError, Read)> {
        if let Err(why) = namespace.admits(&c) {
            return Err((SendError::Refused(why), c));
        }
        let tag = match self.tag(Ring::Io) {
            Ok(tag) => tag,
            Err(e) => return Err((e, c)),
        };
        self.send(p, Ring::Io, tag, c.entry());
        self.tags.put(tag, Ring::Io, due, Some(c.buffer));
        Ok(tag)
    }

    fn tag(&self, ring: Ring) -> Result<u8, SendError> {
        match self.fault {
            Some(f) => Err(SendError::Fault(f)),
            None => self.tags.free(ring).ok_or(SendError::Busy),
        }
    }

    fn send<P: AnsPort>(&self, p: &P, ring: Ring, tag: u8, e: EntryOf) {
        let (at, bell) = match ring {
            Ring::Admin => (&self.at.admin, LINEAR_ASQ_DB),
            Ring::Io => (&self.at.io, LINEAR_IOSQ_DB),
        };
        p.store(at.tcb(tag), &e.tcb(tag));
        p.store(at.commands + u64::from(tag) * SQE_BYTES as u64, &e.sqe(tag));
        p.publish();
        p.write32(bell, u32::from(tag));
    }
}
