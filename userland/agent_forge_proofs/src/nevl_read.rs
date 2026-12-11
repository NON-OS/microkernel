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

//! An NEVL v1 reader written from abi/event_log.md alone, so the forge
//! writer is checked against the format, not against itself: the header,
//! each record sequence, time, source and length, the SHA-256 chain, and
//! every seal against the chain just before it.

use agent_forge::nevl::SEAL_EVERY;

use crate::sha256::sha256;

/// One record: its sequence number, time, kind and body.
pub type Read = (u64, u64, u16, Vec<u8>);

/// Every record of a log, or why the log is not one.
pub fn read(log: &[u8]) -> Result<Vec<Read>, String> {
    let header = log.get(..32).ok_or("no header")?;
    if &header[..4] != b"NEVL"
        || header[4..6] != 1u16.to_le_bytes()
        || header[6..8] != 32u16.to_le_bytes()
    {
        return Err("not an NEVL v1 header".into());
    }
    let mut chain = sha256(&[&b"NONOS.eventlog.chain.v1"[..], header].concat());
    let (mut at, mut out, mut last_t, mut since) = (32, Vec::new(), 0u64, 0u64);
    while at < log.len() {
        let head = log.get(at..at + 24).ok_or("a record head is cut short")?;
        let num = |a: usize, n: usize| {
            head[a..a + n].iter().rev().fold(0u64, |v, b| v << 8 | u64::from(*b))
        };
        let (seq, t, kind, source, len) =
            (num(0, 8), num(8, 8), num(16, 2) as u16, num(18, 2) as u16, num(20, 4) as usize);
        let body = log.get(at + 24..at + 24 + len).ok_or("a body is cut short")?.to_vec();
        if seq != out.len() as u64 || t < last_t || source != kind >> 8 || len > 4096 {
            return Err(format!(
                "record {seq} breaks the sequence, the clock, its source or the body limit"
            ));
        }
        if kind == 0x0001 {
            if body != chain {
                return Err(format!("the seal at {seq} does not match the chain"));
            }
            since = 0;
        } else {
            since += 1;
            if since > SEAL_EVERY {
                return Err(format!("no seal within {SEAL_EVERY} records at {seq}"));
            }
        }
        chain = sha256(&[&chain[..], &log[at..at + 24 + len]].concat());
        last_t = t;
        out.push((seq, t, kind, body));
        at += 24 + len;
    }
    Ok(out)
}

/// The kinds of a log, in order.
pub fn kinds(records: &[Read]) -> Vec<u16> {
    records.iter().map(|r| r.2).collect()
}
