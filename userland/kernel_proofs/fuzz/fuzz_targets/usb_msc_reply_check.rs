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

//! The checks of the `usb_msc_reply` fuzz target: what each block call and
//! the state reply of driver.usb_msc0's client must give for a status and
//! body, and what it must send, by an independent reading.

use crate::hardware::usb_msc::error::DriverUsbMscError as E;
use crate::hardware::usb_msc::io::{geometry, read_blocks};
use crate::hardware::usb_msc::report::state_reply;
use crate::hardware::write_blocks;

fn lifted(status: i32) -> Result<(), E> {
    Err(match status {
        0 => return Ok(()),
        -11 | -16 | -110 => E::NotReady,
        -19 | -123 => E::NoDevice,
        -13 => E::AccessDenied,
        -22 => E::InvalidArgument,
        -6 => E::OutOfRange,
        -90 => E::OversizedRequest,
        -95 => E::BlockSize,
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

pub fn check(pick: u8, size: u8, status: i32, body: &[u8]) {
    let lba = u64::from(size) << 24 | u64::from(pick);
    match pick % 4 {
        0 => match (geometry(), lifted(status)) {
            (Err(e), Err(w)) => assert_eq!(e, w),
            (Err(e), Ok(())) => assert!(e == E::ProtocolMismatch && body.len() < 12, "{e:?}"),
            (Ok((blocks, len)), Ok(())) => {
                assert_eq!(
                    (blocks.to_le_bytes(), len.to_le_bytes()),
                    (body[..8].try_into().unwrap(), body[8..12].try_into().unwrap())
                );
            }
            (Ok(_), Err(w)) => panic!("a geometry under {w:?}"),
        },
        1 => {
            let len = length(pick, size, body);
            let mut out = vec![0xA5u8; len];
            let want = match refused(len) {
                Some(e) => Err(e),
                None => lifted(status).and_then(|()| match body.len() == len {
                    true => Ok(()),
                    false => Err(E::ProtocolMismatch),
                }),
            };
            assert_eq!(read_blocks(lba, &mut out), want, "a read of {len} bytes");
            match want {
                Ok(()) => assert_eq!(out, body, "the sectors read"),
                Err(_) => {
                    assert!(out.iter().all(|&b| b == 0xA5), "a refused read wrote the buffer")
                }
            }
            let asked = [&lba.to_le_bytes()[..], &((len / 512) as u32).to_le_bytes()].concat();
            assert_eq!(
                crate::SENT.take(),
                refused(len).map_or(vec![(0x21, asked)], |_| vec![]),
                "the read sent"
            );
        }
        2 => {
            let len = length(pick, size, body);
            let data: Vec<u8> = (0..len).map(|i| (i as u8).wrapping_mul(13) ^ size).collect();
            let want = refused(len).map_or_else(|| lifted(status), Err);
            assert_eq!(write_blocks(lba, &data), want, "a write of {len} bytes");
            let framed =
                [&lba.to_le_bytes()[..], &((len / 512) as u32).to_le_bytes(), &data].concat();
            assert_eq!(
                crate::SENT.take(),
                refused(len).map_or(vec![(0x22, framed)], |_| vec![]),
                "the write sent"
            );
        }
        _ => {
            let got = state_reply();
            let held = status == 0 && body.len() >= 68;
            assert_eq!(got.is_some(), held, "a state reply of {} bytes under {status}", body.len());
            let Some(reply) = got else { return };
            assert!(!reply.report.is_empty(), "a report said in no words");
            let generation = match body.len() {
                68 => Some(0),
                n if n >= 72 => Some(u32::from_le_bytes(body[68..72].try_into().unwrap())),
                _ => None,
            };
            assert_eq!(reply.generation, generation, "the generation");
        }
    }
}
