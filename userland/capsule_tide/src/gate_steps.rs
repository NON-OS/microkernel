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
//! The steps of a timed session: the counters of the engine, and the waves run
//! until the service is idle, with the clock at the first token and at the
//! last.

use crate::gate_call::{body, call, Nothing};
use crate::host::TideHost;
use tide_abi::{Op, Status};
use tide_engine::service::{Host, Service};

pub fn status(host: &mut TideHost, s: &mut Service) -> Result<Status, (&'static str, i32)> {
    call(s, host, Op::Status, &Nothing, &[]).and_then(|b| body(&b)).map_err(|e| ("status", e))
}

/// Steps until the session is done: the clock at its first token, the
/// tokens it made, the clock at its last.
pub fn steps(
    host: &mut TideHost,
    s: &mut Service,
) -> Result<(u64, usize, u64), (&'static str, i32)> {
    let (mut first, mut made) = (None, 0);
    while s.busy() {
        made += s.step(host, 1).map_err(|_| ("wave", -5))?;
        if made > 0 && first.is_none() {
            first = Some(host.now_ms());
        }
    }
    let ended = host.now_ms();
    Ok((first.unwrap_or(ended), made, ended))
}
