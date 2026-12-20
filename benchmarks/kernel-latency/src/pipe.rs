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

//! A call and its reply between two threads over a pair of pipes: the
//! usual Linux IPC round trip, beside the futex form so the figure can be
//! read against the ones other Linux comparisons publish. Eight bytes each
//! way, as the NONOS call carries; the reply must echo the call.

use std::io::{pipe, PipeReader, PipeWriter, Read, Write};

use crate::stats::spread;
use crate::{Clock, ROUNDS, STOP};

fn serve(mut from: PipeReader, mut to: PipeWriter) -> std::io::Result<()> {
    let mut b = [0u8; 8];
    loop {
        from.read_exact(&mut b)?;
        to.write_all(&b)?;
        if u64::from_le_bytes(b) == STOP {
            return Ok(());
        }
    }
}

fn call(to: &mut PipeWriter, from: &mut PipeReader, m: u64) -> std::io::Result<u64> {
    to.write_all(&m.to_le_bytes())?;
    let mut b = [0u8; 8];
    from.read_exact(&mut b)?;
    Ok(u64::from_le_bytes(b))
}

pub(crate) fn call_reply(clock: &Clock) -> Result<(u64, u64), String> {
    let (req_r, mut req_w) = pipe().map_err(|e| format!("pipe: {e}"))?;
    let (mut rep_r, rep_w) = pipe().map_err(|e| format!("pipe: {e}"))?;
    let server = std::thread::spawn(move || serve(req_r, rep_w));
    let mut ns = Vec::with_capacity(ROUNDS);
    for i in 0..2 * ROUNDS as u64 {
        let t0 = clock.now();
        let got = call(&mut req_w, &mut rep_r, i);
        let t1 = clock.now();
        match got {
            Ok(v) if v == i => {}
            other => return Err(format!("call {i} returned {other:?}")),
        }
        if i >= ROUNDS as u64 {
            ns.push(clock.ns(t0, t1));
        }
    }
    let stopped = call(&mut req_w, &mut rep_r, STOP).map_err(|e| e.to_string());
    match server.join() {
        Ok(Ok(())) if stopped == Ok(STOP) => Ok(spread(&mut ns)),
        Ok(e) => Err(format!("stop answered {stopped:?}, the server ended with {e:?}")),
        Err(_) => Err("the server thread panicked".into()),
    }
}
