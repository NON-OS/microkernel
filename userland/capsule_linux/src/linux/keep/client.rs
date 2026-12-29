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

//! The run role's client of the keep role: a record handed over in frames
//! of the keep wire, and the disk asked for what a put whose answer was lost
//! left behind. The run role reads its own home's records (ForeignExec) and
//! writes none of them.

use nonos_app_skeleton::discover::lookup_service;
use nonos_libc::ipc_call;

use alloc::vec::Vec;

use super::keeper::Keep;
use super::key::Forget;
use super::open::Disk;
use super::record::hash;
use super::rule::{Fault, Heads};
use super::wire::{
    drop_body, frame, name, put_body, Put, DROP, FORGET, HEADER, MAX_BODY, OK, ON_DISK, PUT,
    PUT_HEAD,
};

pub const KEEP_ROLE: &[u8] = b"app.linux.keep";
/// How long one frame waits for the keep role: a chunk is fed in that.
const CALL_MS: u64 = 10_000;

pub struct Client {
    pub home: [u8; 8],
}

impl Client {
    fn call(&self, op: u8, body: &[u8]) -> Option<u8> {
        let port = lookup_service(KEEP_ROLE)?.port;
        let tx = frame(op, 0, body)?;
        let mut rx = [0u8; HEADER];
        let n = ipc_call(port as u64, &tx, &mut rx, CALL_MS);
        (n >= HEADER as i64 && rx[4] == op).then_some(rx[5])
    }
}

impl Keep for Client {
    fn put(&mut self, kind: u8, seq: u64, sealed: &[u8]) -> bool {
        let sha = sha256(sealed);
        let (total, step) = (sealed.len() as u64, MAX_BODY - PUT_HEAD);
        let mut at = 0usize;
        loop {
            let chunk = &sealed[at..(at + step).min(sealed.len())];
            let p = Put { kind, seq, offset: at as u64, total, sha, chunk };
            let Some(body) = put_body(&p) else { return false };
            at += chunk.len();
            match self.call(PUT, &body) {
                Some(ON_DISK) if at == sealed.len() => return true,
                Some(OK) if at < sealed.len() => {}
                _ => return false,
            }
        }
    }

    fn there(&mut self, kind: u8, seq: u64) -> Option<[u8; 32]> {
        super::disk::whole(&name(&self.home, kind, seq)).ok().flatten().map(|b| hash(&b))
    }

    fn drop(&mut self, kind: u8, seq: u64) {
        let _ = self.call(DROP, &drop_body(kind, seq));
    }
}

/// The volume's own hash of a record, which the keep role names its file by.
fn sha256(b: &[u8]) -> [u8; 32] {
    nonos_hash::sha256(b)
}

impl Forget for Client {
    fn forget(&mut self) -> bool {
        self.call(FORGET, &[]) == Some(OK)
    }
}

impl Heads for Client {
    fn head(&mut self, name: &[u8], want: usize) -> Result<Option<Vec<u8>>, Fault> {
        super::disk::head(name, want)
    }
}

impl Disk for Client {
    fn whole(&mut self, name: &[u8]) -> Result<Option<Vec<u8>>, Fault> {
        super::disk::whole(name)
    }
}
