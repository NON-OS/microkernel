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
//! The line of the city to net.nym: a session of its own, the address of this client,
//! a destination set before each send, and a read of what was delivered
//! that never waits. Each call says why it failed in words the Agora panel
//! shows.

use alloc::vec;
use alloc::vec::Vec;

use city_agora::nym_says::{says, E_OK, E_RX_EMPTY};
use city_agora::nymwire::{
    reply, request, OP_ADDRESS, OP_LISTEN_INBOX, OP_OPEN_SESSION, OP_RECV_BATCH, OP_SEND,
    OP_SET_DESTINATION,
};
use city_agora::Address;
use nonos_libc::{ipc_call, slice::service::service_lookup_into};

/// A mixnet send builds Sphinx packets and writes them to a gateway.
const TIMEOUT_MS: u64 = 15_000;
const REPLY_MAX: usize = 34 * 1024;
pub struct Line {
    port: u32,
    session: u32,
    next: u32,
}

impl Line {
    /// Finds net.nym, opens a session, and has it take the mail sealed to
    /// the address of this client, which reaches no other session.
    pub fn open() -> Result<Line, &'static str> {
        let (mut port, mut pid) = (0u32, 0u32);
        let name = b"net.nym";
        if service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid)) != 0 || port == 0 {
            return Err("net.nym is not running");
        }
        let mut line = Line { port, session: 0, next: 1 };
        let body = line.call(OP_OPEN_SESSION, &[])?;
        let id = body.get(..4).ok_or("net.nym answered short")?;
        line.session = u32::from_le_bytes([id[0], id[1], id[2], id[3]]);
        let body = line.with_session(&[]);
        line.call(OP_LISTEN_INBOX, &body)?;
        Ok(line)
    }

    fn call(&mut self, op: u16, body: &[u8]) -> Result<Vec<u8>, &'static str> {
        match self.answer(op, body)? {
            (E_OK, body) => Ok(body),
            (code, _) => Err(says(code)),
        }
    }

    /// net.nym reply code and body, for a request it answered.
    fn answer(&mut self, op: u16, body: &[u8]) -> Result<(u16, Vec<u8>), &'static str> {
        self.next = self.next.wrapping_add(1);
        let tx = request(op, self.next, body);
        let mut rx = vec![0u8; REPLY_MAX];
        let got = ipc_call(self.port as u64, &tx, &mut rx[..], TIMEOUT_MS);
        if got <= 0 {
            return Err("net.nym did not answer");
        }
        let (code, body) =
            reply(&rx[..got as usize]).ok_or("net.nym answered in a way it should not")?;
        Ok((code, body.to_vec()))
    }

    fn with_session(&self, more: &[u8]) -> Vec<u8> {
        let mut body = self.session.to_le_bytes().to_vec();
        body.extend_from_slice(more);
        body
    }

    pub fn address(&mut self) -> Result<Address, &'static str> {
        let body = self.with_session(&[]);
        Address::from_bytes(&self.call(OP_ADDRESS, &body)?).ok_or("net.nym gave no address")
    }

    /// Sends the bytes of one frame to `to`.
    pub fn send(&mut self, to: &Address, frame: &[u8]) -> Result<(), &'static str> {
        let dest = self.with_session(&to.bytes());
        self.call(OP_SET_DESTINATION, &dest)?;
        let body = self.with_session(frame);
        self.call(OP_SEND, &body).map(|_| ())
    }

    /// What was delivered since the last read, as batch records.
    pub fn receive(&mut self) -> Result<Vec<u8>, &'static str> {
        let body = self.with_session(&0u32.to_le_bytes());
        match self.answer(OP_RECV_BATCH, &body)? {
            (E_OK, batch) => Ok(batch),
            (E_RX_EMPTY, _) => Ok(Vec::new()),
            (code, _) => Err(says(code)),
        }
    }
}
