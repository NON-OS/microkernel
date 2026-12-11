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

//! The pure helpers the handlers answer through: the reply frame
//! (server/call.rs), the refusal codes (server/status.rs), keccak-256
//! (keccak.rs) and the scrub (wipe.rs).

use nonos_marketplace_abi::Keccak;
use nonos_nox_meter::MeterError;
use nonos_payment_proto as p;

use crate::fixtures::framed;
use crate::keccak::Host;
use crate::server::{status_of, Call};
use crate::wipe::wipe;

const ALL: [MeterError; 17] = [
    MeterError::OverDeposit,
    MeterError::Expired,
    MeterError::OverBudget,
    MeterError::Overflow,
    MeterError::NoChannel,
    MeterError::Frozen,
    MeterError::NoGas,
    MeterError::Full,
    MeterError::Untrusted,
    MeterError::Mismatch,
    MeterError::NotMetered,
    MeterError::BelowMinimum,
    MeterError::Duplicate,
    MeterError::Corrupt,
    MeterError::NothingOwed,
    MeterError::TooEarly,
    MeterError::Paused,
];

#[test]
fn every_refusal_is_a_nonzero_status() {
    assert!(ALL.iter().all(|e| status_of(*e) != 0));
}

#[test]
fn the_refusals_the_order_path_meets_read_as_the_wire_names_them() {
    assert_eq!(status_of(MeterError::NoChannel), p::ENOENT);
    assert_eq!(status_of(MeterError::Expired), p::ETIME);
    assert_eq!(status_of(MeterError::Mismatch), p::EPROTO);
    assert_eq!(status_of(MeterError::Overflow), p::EOVERFLOW);
}

#[test]
fn a_reply_echoes_the_request_and_carries_the_body() {
    let req = Call { op: 9, flags: 3, id: 77, body: &[], sender: 1 };
    let out = req.answer(0, b"done");
    let (h, payload) = p::parse_header(&out).expect("a whole frame");
    assert_eq!((h.op, h.flags, h.request_id), (9, 3, 77));
    assert_eq!(payload, [&0i32.to_le_bytes()[..], b"done"].concat());
}

#[test]
fn a_refused_result_carries_the_status_and_no_body() {
    let req = Call { op: 9, flags: 0, id: 5, body: &[], sender: 1 };
    assert_eq!(framed(&req.result(Err(p::ENOENT)), 9, 5), (p::ENOENT, Vec::new()));
    assert_eq!(framed(&req.result(Ok(vec![1, 2])), 9, 5), (0, vec![1, 2]));
}

#[test]
fn keccak_is_keccak_256() {
    // keccak256("") and keccak256("abc"), the Ethereum vectors.
    assert_eq!(
        Host.keccak256(b""),
        hex("c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470")
    );
    assert_eq!(
        Host.keccak256(b"abc"),
        hex("4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45")
    );
}

#[test]
fn wipe_zeroes_every_byte() {
    let mut b = [0xa5u8; 67];
    wipe(&mut b);
    assert!(b.iter().all(|x| *x == 0));
}

fn hex(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).expect("hex");
    }
    out
}
