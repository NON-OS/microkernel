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

//! The checks of the `ahci_reply` fuzz target: what each client call of the
//! AHCI driver must give for a status and body, by an independent reading.

use crate::ahci::client::{capacity, controller_info, port_list, read_blocks};
use crate::ahci::error::DriverAhciError as E;

fn lifted(status: i32) -> E {
    match status {
        -22 => E::InvalidArgument,
        -6 => E::OutOfRange,
        -19 => E::Dead,
        -90 => E::OversizedRequest,
        _ => E::DeviceFailure,
    }
}

fn word(b: &[u8], at: usize) -> [u8; 4] {
    b[at..at + 4].try_into().unwrap()
}

/// A port list's count is its first word, capped at 32; it is taken exactly
/// when the body holds that many 36-byte entries.
fn listed(body: &[u8]) -> Option<usize> {
    let n = u32::from_le_bytes(body.get(..4)?.try_into().ok()?).min(32) as usize;
    (body.len() >= 4 + n * 36).then_some(n)
}

pub fn check(pick: u8, size: u8, status: i32, body: &[u8]) {
    let want_err = |n: usize| match status {
        0 => (body.len() < n).then_some(E::ProtocolMismatch),
        s => Some(lifted(s)),
    };
    match pick % 4 {
        0 => match (capacity(), want_err(8)) {
            (Err(e), Some(w)) => assert_eq!(e, w),
            (Ok(c), None) => assert_eq!(c.to_le_bytes(), body[..8], "the capacity"),
            (got, want) => panic!("capacity {got:?}, want {want:?}"),
        },
        1 => match (controller_info(), want_err(24)) {
            (Err(e), Some(w)) => assert_eq!(e, w),
            (Ok(c), None) => {
                let back = [c.cap, c.ghc, c.pi, c.version, c.cap2].map(u32::to_le_bytes).concat();
                assert_eq!(
                    (&back[..], c.port_count),
                    (&body[..20], body[20]),
                    "every field in place"
                );
            }
            (got, want) => panic!("controller info {got:?}, want {want:?}"),
        },
        2 => match (port_list(), status) {
            (Err(e), 0) => assert!(e == E::ProtocolMismatch && listed(body).is_none(), "{e:?}"),
            (Err(e), s) => assert_eq!(e, lifted(s)),
            (Ok(list), 0) => {
                assert_eq!(Some(list.len()), listed(body), "no more than the cap or declared");
                for (i, p) in list.iter().enumerate() {
                    let o = 4 + i * 36;
                    assert_eq!([p.index, p.implemented, p.present, p.kind], body[o..o + 4]);
                    let regs = [p.ssts, p.sig, p.interrupt_status, p.command_status];
                    let more =
                        [p.task_file_data, p.sata_error, p.active_commands, p.issued_commands];
                    for (k, r) in regs.into_iter().chain(more).enumerate() {
                        assert_eq!(r.to_le_bytes(), word(body, o + 4 + k * 4), "port {i} word {k}");
                    }
                }
            }
            (Ok(_), s) => panic!("a port list under status {s}"),
        },
        _ => {
            // A buffer of whole sectors, or one byte more under the low bit.
            let len = match pick & 0x40 != 0 {
                true => body.len(),
                false => usize::from(size >> 1) * 512 + usize::from(size & 1),
            };
            let mut out = vec![0xA5u8; len];
            let want = if len == 0 || len % 512 != 0 {
                Some(E::InvalidArgument)
            } else if len > 64 * 512 {
                Some(E::OversizedRequest)
            } else if status != 0 {
                Some(lifted(status))
            } else {
                (body.len() != len).then_some(E::ProtocolMismatch)
            };
            match (read_blocks(u64::from(size), &mut out), want) {
                (Err(e), Some(w)) => {
                    assert_eq!(e, w);
                    assert!(out.iter().all(|&b| b == 0xA5), "a refused read wrote the buffer");
                }
                (Ok(()), None) => assert_eq!(out, body, "the sectors read"),
                (got, want) => panic!("read of {len} {got:?}, want {want:?}"),
            }
        }
    }
}
