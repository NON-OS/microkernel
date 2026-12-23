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

//! The checks of the `hda_reply` fuzz target: what each client call of the HDA
//! driver must give for a status and body, by an independent reading.

use crate::hda::client::{codec_list, codec_mask, controller_info, stream_layout};
use crate::hda::error::DriverHdaError;

/// A list's count is its first word, capped; it is taken exactly when the
/// body holds that many entries.
fn listed(body: &[u8], cap: usize, entry: usize) -> Option<usize> {
    let n = u32::from_le_bytes(body.get(..4)?.try_into().ok()?).min(cap as u32) as usize;
    (body.len() >= 4 + n * entry).then_some(n)
}

pub fn check(pick: u8, status: i32, body: &[u8]) {
    let lifted =
        if status == -22 { DriverHdaError::InvalidArgument } else { DriverHdaError::DeviceFailure };
    let short = DriverHdaError::ProtocolMismatch;
    let want_err =
        |n: usize| if status != 0 { Some(lifted) } else { (body.len() < n).then_some(short) };
    match pick % 4 {
        0 => match (codec_mask(), want_err(8)) {
            (Err(e), Some(w)) => assert_eq!(e, w),
            (Ok(m), None) => assert_eq!(
                [&m.mask.to_le_bytes()[..], &m.count.to_le_bytes()].concat(),
                [&body[..2], &body[4..8]].concat()
            ),
            (got, want) => panic!("codec mask {got:?}, want {want:?}"),
        },
        1 => match (controller_info(), want_err(28)) {
            (Err(e), Some(w)) => assert_eq!(e, w),
            (Ok(c), None) => {
                let mut back = [
                    &c.gcap.to_le_bytes()[..],
                    &[c.vmin, c.vmaj],
                    &c.outpay.to_le_bytes(),
                    &c.inpay.to_le_bytes(),
                ]
                .concat();
                back.extend(
                    [
                        &c.gctl.to_le_bytes()[..],
                        &c.statests.to_le_bytes(),
                        &c.gsts.to_le_bytes(),
                        &c.intctl.to_le_bytes(),
                        &c.intsts.to_le_bytes(),
                    ]
                    .concat(),
                );
                back.extend([c.input_streams, c.output_streams, c.bidi_streams, c.addr64]);
                assert_eq!(back, &body[..28], "every field the bytes at its place");
            }
            (got, want) => panic!("controller info {got:?}, want {want:?}"),
        },
        2 => match (codec_list(), status) {
            (Err(e), 0) => assert!(e == short && listed(body, 15, 8).is_none(), "{e:?}"),
            (Err(e), _) => assert_eq!(e, lifted),
            (Ok(list), 0) => {
                assert_eq!(
                    Some(list.len()),
                    listed(body, 15, 8),
                    "no more than the cap or declared"
                );
                for (i, c) in list.iter().enumerate() {
                    let back = [
                        &[c.address, c.ok][..],
                        &c.vendor_id.to_le_bytes(),
                        &c.device_id.to_le_bytes(),
                    ]
                    .concat();
                    assert_eq!(back, &body[4 + i * 8..10 + i * 8], "codec {i}");
                }
            }
            (Ok(_), _) => panic!("a codec list under status {status}"),
        },
        _ => match (stream_layout(), status) {
            (Err(e), 0) => assert!(e == short && listed(body, 64, 8).is_none(), "{e:?}"),
            (Err(e), _) => assert_eq!(e, lifted),
            (Ok(list), 0) => {
                assert_eq!(
                    Some(list.len()),
                    listed(body, 64, 8),
                    "no more than the cap or declared"
                );
                for (i, s) in list.iter().enumerate() {
                    let back = [
                        &[s.kind, s.local_index][..],
                        &s.global_index.to_le_bytes(),
                        &s.mmio_offset.to_le_bytes(),
                    ]
                    .concat();
                    assert_eq!(back, &body[4 + i * 8..12 + i * 8], "stream {i}");
                }
            }
            (Ok(_), _) => panic!("a stream layout under status {status}"),
        },
    }
}
