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

//! A namespace that changed under the driver. The driver asks for no
//! Asynchronous Event, so it looks again where a change shows: when the
//! kernel asks the capacity, and when a command is answered LBA Out of
//! Range. The namespace's Identify page is read again; a new size is taken
//! and said in plain words, and a namespace gone or given another block
//! size takes the queue with it, as a deleted one does.

use crate::admin::{AdminQueue, NamespaceIdentity};
use crate::log::{emit, Line};
use crate::nvm::IoQueue;
use crate::setup::Device;

/// What the namespace's Identify page says against the queue built for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Same,
    /// Its size in blocks went from the first to the second.
    Resized(u64, u64),
    /// No namespace, an empty one, metadata, or another block size: the
    /// queue's transfers no longer fit it.
    Gone,
}

/// Pure, so the host proofs hold it.
pub const fn change(blocks: u64, lba_size: u32, ns: &NamespaceIdentity) -> Change {
    if ns.size_lba == 0 || ns.lba_size != lba_size || ns.metadata_size != 0 {
        Change::Gone
    } else if ns.size_lba == blocks {
        Change::Same
    } else {
        Change::Resized(blocks, ns.size_lba)
    }
}

/// Read the served namespace's Identify page again and follow it; a drive
/// whose CSTS reads all ones is taken as gone first, with no command. A page
/// that does not come is left at that: the admin wait has said why, and the
/// queue keeps the size it had.
pub fn refresh(device: &Device, admin: &mut AdminQueue, io: &mut Option<IoQueue>) {
    let Some(queue) = io.as_mut() else { return };
    // A drive pulled out answers no admin command either: not sat out.
    if device.csts() == u32::MAX {
        *io = None;
        let mut line = Line::new();
        line.text(b"the disk is gone (pulled out or without power); ");
        line.text(b"reads and writes of its files now fail at once");
        emit(&mut line);
        return;
    }
    let nsid = queue.namespace();
    let stride = device.info.doorbell_stride();
    let Ok(page) = admin.identify_namespace(device.regs, stride, nsid) else { return };
    let ns = NamespaceIdentity::parse(nsid, page);
    match change(queue.capacity_sectors, queue.lba_size, &ns) {
        Change::Same => {}
        Change::Resized(from, to) => {
            queue.capacity_sectors = to;
            let mut line = Line::new();
            line.text(b"namespace ").dec(nsid as u64).text(b" changed size, from ").dec(from);
            line.text(b" to ").dec(to).text(b" blocks of ").dec(queue.lba_size as u64);
            line.text(b" bytes; reads and writes past its new end are refused");
            emit(&mut line);
        }
        Change::Gone => {
            *io = None;
            let mut line = Line::new();
            line.text(b"namespace ").dec(nsid as u64);
            line.text(b" is gone from the disk or was formatted anew; ");
            line.text(b"reads and writes of its files now fail at once");
            emit(&mut line);
        }
    }
}
