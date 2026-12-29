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

//! The DHCP client's lease-status answer read: bound, not yet, a link that
//! got no lease, or no network card NØNOS can start, and when bound the address, gateway and DNS
//! server it holds.

use super::lease::{Lease, NetStatus};

// Generous: a bound net_core spends most of a poll draining frames, so a short
// deadline misses its reply and the panel wrongly reads the stack as absent.
const STATE_BOUND: u8 = 3;
const STATE_NO_CARD: u8 = 0;
const STATE_NO_LEASE: u8 = 2;

pub const MAGIC_NDHC: u32 = 0x4E44_4843;
pub const VERSION: u16 = 1;
pub const OP_LEASE_STATUS: u16 = 3;
pub const HDR_LEN: usize = 20;
pub const BODY_LEN: usize = 22;

/// The body of a lease-status answer of which `got` bytes arrived in
/// `resp`, or None unless it is a whole NDHC lease answer with no error: an
/// error answer is never read as a lease.
pub fn lease_body(resp: &[u8], got: i64) -> Option<&[u8]> {
    let got = usize::try_from(got).ok()?.min(resp.len());
    let r = resp.get(..HDR_LEN + BODY_LEN).filter(|_| got >= HDR_LEN + BODY_LEN)?;
    let (u16_at, u32_at) = (
        |i: usize| u16::from_le_bytes([r[i], r[i + 1]]),
        |i: usize| u32::from_le_bytes([r[i], r[i + 1], r[i + 2], r[i + 3]]),
    );
    let ours = u32_at(0) == MAGIC_NDHC && u16_at(4) == VERSION && u16_at(6) == OP_LEASE_STATUS;
    let whole = u16_at(8) == 0 && u32_at(16) as usize >= BODY_LEN;
    (ours && whole).then(|| &r[HDR_LEN..])
}

// Decode the 22-byte body: state, address fields, then the bound port.
pub fn decode(b: &[u8]) -> NetStatus {
    let bound = u32::from_le_bytes([b[18], b[19], b[20], b[21]]);
    if b[0] == STATE_NO_CARD {
        return NetStatus::NoCard;
    }
    if b[0] == STATE_NO_LEASE {
        return NetStatus::NoLease { port: bound };
    }
    if b[0] != STATE_BOUND {
        return NetStatus::Unbound { port: bound };
    }
    let lease = Lease {
        ip: [b[1], b[2], b[3], b[4]],
        prefix: b[5],
        gw: [b[6], b[7], b[8], b[9]],
        dns: [b[10], b[11], b[12], b[13]],
    };
    NetStatus::Bound { lease, port: bound }
}
