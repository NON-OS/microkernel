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

//! The checks of the `virtio_blk_reply` fuzz target: what each client call
//! of a virtio-blk driver must give for a status and body, and what it must
//! send, by an independent reading.

use crate::hardware::virtio_blk::client::serial::serial;
use crate::hardware::virtio_blk::client::{capacity::capacity, read_blocks::read_blocks};
use crate::hardware::virtio_blk::error::DriverBlkError as E;
use crate::hardware::write_blocks;

fn lifted(status: i32) -> Result<(), E> {
    Err(match status {
        0 => return Ok(()),
        -22 => E::InvalidArgument,
        -6 => E::OutOfRange,
        -90 => E::OversizedRequest,
        _ => E::DeviceFailure,
    })
}

/// Whole sectors, a byte more under the low bit, or the filled reply's length.
fn length(pick: u8, size: u8, body: &[u8]) -> usize {
    match pick & 0x40 != 0 {
        true => body.len(),
        false => usize::from(size >> 1) * 512 + usize::from(size & 1),
    }
}

/// A read or write refused before it is sent: other than 1 to 64 sectors.
fn refused(len: usize) -> Option<E> {
    match len {
        0 => Some(E::InvalidArgument),
        n if n % 512 != 0 => Some(E::InvalidArgument),
        n if n > 64 * 512 => Some(E::OversizedRequest),
        _ => None,
    }
}

/// The one request a call sends to instance `n`: its op and body.
fn one(n: usize, op: u16, body: &[u8]) -> Vec<(usize, Vec<u8>)> {
    vec![(n, [&op.to_le_bytes()[..], body].concat())]
}

pub fn check(pick: u8, size: u8, status: i32, body: &[u8]) {
    let (n, lba) = (usize::from(pick >> 4 & 3), u64::from(size) << 40 | u64::from(pick));
    let taken =
        |need: bool| lifted(status).and_then(|()| need.then_some(()).ok_or(E::ProtocolMismatch));
    match pick % 4 {
        0 => {
            let got = capacity(n);
            assert_eq!(
                got.map(|_| ()),
                taken(body.len() >= 8),
                "a capacity of {} bytes",
                body.len()
            );
            if let Ok(c) = got {
                assert_eq!(c.to_le_bytes(), body[..8], "the capacity");
            }
            assert_eq!(crate::SENT.take(), one(n, 2, &[]), "the capacity asked");
        }
        1 => {
            let got = serial(n);
            assert_eq!(
                got.map(|_| ()),
                taken(body.len() == 20),
                "a serial of {} bytes",
                body.len()
            );
            if let Ok(s) = got {
                assert_eq!(s, body, "the serial");
            }
            assert_eq!(crate::SENT.take(), one(n, 6, &[]), "the serial asked");
        }
        2 => {
            let len = length(pick, size, body);
            let mut out = vec![0xA5u8; len];
            let want = refused(len).map_or_else(|| taken(body.len() == len), Err);
            assert_eq!(read_blocks(n, lba, &mut out), want, "a read of {len} bytes");
            match want {
                Ok(()) => assert_eq!(out, body, "the sectors read"),
                Err(_) => {
                    assert!(out.iter().all(|&b| b == 0xA5), "a refused read wrote the buffer")
                }
            }
            let asked = [&lba.to_le_bytes()[..], &((len / 512) as u32).to_le_bytes()].concat();
            let sent = refused(len).map_or_else(|| one(n, 3, &asked), |_| vec![]);
            assert_eq!(crate::SENT.take(), sent, "the read sent");
        }
        _ => {
            let len = length(pick, size, body);
            let data: Vec<u8> = (0..len).map(|i| (i as u8).wrapping_mul(13) ^ size).collect();
            let want = refused(len).map_or_else(|| lifted(status), Err);
            assert_eq!(write_blocks(n, lba, &data), want, "a write of {len} bytes");
            let framed =
                [&lba.to_le_bytes()[..], &((len / 512) as u32).to_le_bytes(), &data].concat();
            let sent = refused(len).map_or_else(|| one(n, 4, &framed), |_| vec![]);
            assert_eq!(crate::SENT.take(), sent, "the write sent");
        }
    }
}
