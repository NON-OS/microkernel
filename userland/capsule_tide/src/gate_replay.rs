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
//! Every request the gate ran, its inference record taken and re-run
//! (R7): a line per record and the determinism rate of the class.

use crate::gate_call::{body, call};
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use alloc::vec::Vec;
use tide_abi::{Handle, ModelInfo, Op, RecordHead, ReplayCall, ReplayVerdict};
use tide_engine::service::Service;

pub fn replay(
    host: &mut TideHost,
    s: &mut Service,
    tier: &str,
    info: &ModelInfo,
    requests: &[Handle],
) -> Result<(), (&'static str, i32)> {
    let mut matched = 0;
    let replayed = requests.len();
    for req in requests {
        let rec = call(s, host, Op::Record, req, &[]).map_err(|e| ("record", e))?;
        let mut r = tide_abi::Reader::new(&rec);
        let head: RecordHead = tide_abi::Body::get(&mut r).map_err(|e| ("record", e.errno()))?;
        let context: Vec<u32> =
            r.tokens(head.n_context).map_err(|e| ("record", e.errno()))?.iter().collect();
        let output: Vec<u32> =
            r.tokens(head.receipt.n_output).map_err(|e| ("record", e.errno()))?.iter().collect();
        let jury = ReplayCall { model: info.handle as u64, head };
        let v: ReplayVerdict = call(s, host, Op::Replay, &jury, &[&context, &output])
            .and_then(|b| body(&b))
            .map_err(|e| ("replay", e))?;
        matched += v.matched as usize;
        let d = head.digest();
        note(format!("[TIDE-GATE] {tier}: record {:02x}{:02x}{:02x}{:02x}: {} tokens, matched {}, first diverging {}\n", d[0], d[1], d[2], d[3], v.tokens, v.matched, v.first_diverging).as_bytes());
    }
    note(
        format!(
            "[TIDE-GATE] {tier}: determinism rate {matched} of {replayed} records re-ran byte for byte\n"
        )
        .as_bytes(),
    );
    Ok(())
}
