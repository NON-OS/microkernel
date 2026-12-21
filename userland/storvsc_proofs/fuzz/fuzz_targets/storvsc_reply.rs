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

//! Any bytes as the completion a Hyper-V storage host sends storvsc, for any
//! command and length, through the driver's own source mounted by
//! storvsc_proofs: an outcome is read only from a whole packet, never
//! reports more moved than was asked, and its sense is the host's own bytes
//! within the bound a sense buffer has.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_scsi::SENSE_MAX;
use storvsc_proofs::vstor::{max_transfer, outcome, reply, Packet};

fuzz_target!(|data: &[u8]| {
    let Some((h, b)) = data.split_first_chunk::<6>() else { return };
    let cdb = &h[..1 + usize::from(h[1] % 5)];
    let len = u32::from_le_bytes([h[2], h[3], h[4], h[5]]);
    let _ = (reply(b), max_transfer(b));
    let Ok(o) = outcome(b, cdb, len) else { return };
    assert!(b.len() >= core::mem::size_of::<Packet>(), "read only from a whole packet");
    assert!(o.residual <= len, "never more moved than was asked");
    assert!(o.sense_len <= SENSE_MAX);
    assert_eq!(&o.sense[..o.sense_len], &b[28..28 + o.sense_len], "the host's own sense");
});
