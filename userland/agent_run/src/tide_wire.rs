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

//! One request to engine.tide and its reply, as abi/engine.toml frames them.

use tide_abi::{read, write, Body, Frame, Op, Reader, WireError};

/// The largest reply this client reads: one poll of a few hundred tokens.
pub const REPLY_BYTES: usize = 64 * 1024;

/// The IPC to engine.tide: one request out, its reply in, or why none came
/// within `timeout_ms`. On NONOS an IPC call to `engine.tide`; a stand-in on
/// the host.
pub trait Wire {
    fn call(
        &mut self,
        request: &[u8],
        reply: &mut [u8],
        timeout_ms: u32,
    ) -> Result<usize, &'static str>;
}

/// How a call failed, in the words the run's log keeps.
pub fn errno_line(op: Op, status: i32) -> &'static str {
    use tide_abi::errno::*;
    match (op, status) {
        (Op::OpenModel, ENOENT) => "the coder model is not on this machine",
        (Op::Tokenize | Op::Detokenize, ENOSYS) => {
            "engine.tide reads no vocabulary of the coder model in this build"
        }
        (_, EBUSY) => "engine.tide is busy with other work",
        (_, ENOMEM) => "engine.tide has no memory for the coder model",
        (_, E2BIG) | (_, ERANGE) => "the ask is larger than engine.tide takes",
        (_, EACCES) => "engine.tide refused this agent",
        (_, ESRCH) => "engine.tide started again since this model was opened",
        (_, ENOSYS) => "engine.tide does not offer what this agent asks",
        _ => "engine.tide refused the request",
    }
}

/// Sends `body` with `tails` as `op` and reads the reply's body as `R`,
/// handing the reader on for token arrays that follow.
pub fn call<W: Wire + ?Sized, B: Body, R: Body>(
    wire: &mut W,
    op: Op,
    body: &B,
    tails: &[&[u32]],
    timeout_ms: u32,
    buf: &mut [u8],
    then: impl FnOnce(R, &mut Reader) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    let mut req =
        alloc::vec![0u8; B::SIZE + Frame::SIZE + 4 * tails.iter().map(|t| t.len()).sum::<usize>()];
    let n = write(&mut req, Frame::request(op), body, tails)
        .map_err(|_| "the ask does not fit one frame")?;
    let got = wire.call(&req[..n], buf, timeout_ms)?;
    let msg = read(&buf[..got.min(buf.len())]).map_err(garbled)?;
    if !msg.frame.reply || msg.frame.op != op {
        return Err("engine.tide answered another request");
    }
    if msg.frame.status < 0 {
        return Err(errno_line(op, msg.frame.status));
    }
    let mut r = msg.body;
    let value = R::get(&mut r).map_err(garbled)?;
    then(value, &mut r)
}

fn garbled(_: WireError) -> &'static str {
    "engine.tide sent a reply this agent cannot read"
}

/// A reply whose body this client does not read.
pub struct Nothing;

impl Body for Nothing {
    const SIZE: usize = 0;

    fn put(&self, _w: &mut tide_abi::Writer) -> Result<(), WireError> {
        Ok(())
    }

    fn get(_r: &mut Reader) -> Result<Self, WireError> {
        Ok(Nothing)
    }
}
