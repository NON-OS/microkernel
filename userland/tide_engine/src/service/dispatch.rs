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
//! A request frame in, a reply frame out.

use super::{Host, Service};
use tide_abi::{errno, read, write, write_failure, Body, Frame, Op, Reader, WireError};

/// Writes a reply carrying `body` and its token arrays.
pub(super) fn reply<B: Body>(
    out: &mut [u8],
    op: Op,
    body: &B,
    tails: &[&[u32]],
) -> Result<usize, i32> {
    write(out, Frame::reply(op, 0), body, tails).map_err(|e| e.errno())
}

/// Reads the body of a call.
pub(super) fn only<B: Body>(r: &mut Reader) -> Result<B, i32> {
    B::get(r).map_err(WireError::errno)
}

/// Every call reads its whole frame: one with bytes left over is refused.
pub(super) fn done(r: &mut Reader) -> Result<(), i32> {
    core::mem::replace(r, Reader::new(&[])).finish().map_err(WireError::errno)
}

impl Service {
    /// Answers one request from the process `caller`. Returns the reply
    /// length in `out`; a frame too damaged to name its op gets no reply, as
    /// there is no op to echo. A session is that of its opener: only `caller`s
    /// that opened one name it.
    pub fn handle(
        &mut self,
        caller: u32,
        host: &mut dyn Host,
        req: &[u8],
        out: &mut [u8],
    ) -> Result<usize, WireError> {
        let mut msg = read(req)?;
        if msg.frame.reply {
            return write_failure(out, msg.frame.op, errno::EINVAL);
        }
        let op = msg.frame.op;
        let r = &mut msg.body;
        let answer = match op {
            Op::OpenModel => self.open_model(caller, host, r, out),
            Op::CloseModel => self.close_model(caller, host, r, out),
            Op::PutPrefix => self.put_prefix(caller, host, r, out),
            Op::OpenSession => self.open_session(caller, host, r, out),
            Op::Submit => self.submit(caller, r, out),
            Op::Poll => self.poll(caller, r, out),
            Op::Cancel | Op::Hibernate | Op::Resume | Op::CloseSession => {
                self.session_op(caller, host, op, r, out)
            }
            Op::Receipt => self.receipt(r, out),
            Op::Status => self.status(host, r, out),
            Op::Record => self.record(caller, r, out),
            Op::Replay => self.replay(caller, host, r, out),
            Op::PutSource => self.put_source(caller, r, out),
            Op::Depart => self.depart(caller, host, r, out),
            Op::Arrive => self.arrive(caller, host, r, out),
            Op::Tokenize => self.tokenize(caller, host, r, out),
            Op::Detokenize => self.detokenize(caller, host, r, out),
        };
        match answer {
            Ok(n) => Ok(n),
            Err(e) => write_failure(out, op, e),
        }
    }
}
