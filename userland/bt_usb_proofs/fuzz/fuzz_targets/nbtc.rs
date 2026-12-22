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

//! Any run of NBTC requests, framed or not, from Settings, the shell or
//! anyone else, between the turns of the link. The driver's control port
//! never panics, and each reply is one whole frame no longer than
//! `REPLY_MAX` that names the request. Only Settings changes the board;
//! the shell reads health, link and battery only; anyone else is refused.
//! A list reply counts what it carries, and names only places that hold
//! a bond.

#![no_main]

extern crate alloc;

#[path = "../../../capsule_driver_bt_usb/src/link/desk.rs"]
mod desk;
mod link {
    pub use super::desk::Answer;
}
#[path = "../../../capsule_driver_bt_usb/src/nbtc/mod.rs"]
mod nbtc;
mod nbtc_model;

use libfuzzer_sys::fuzz_target;
use nbtc::ops::*;
use nbtc::who::Caller;
use nbtc::wire::{decode, BOND_LEN, DATA_AT, HDR_LEN, MAGIC, REPLY_MAX, VERSION};
use nbtc::{answer, busy, caller, Board};
use nbtc_model::{bonds, event, frame, owner_of, seen, word};
use nonos_bt_bond::{MemoryKeys, Store, MAX_BONDS};
use nonos_bt_proto::NO_PLACE;

fuzz_target!(|data: &[u8]| {
    let mut b = Board::new(Store::open(MemoryKeys::default()).unwrap());
    let (mut rest, mut now) = (data, 0u64);
    while let Some((&[t, op, f0, f1, i0, i1, n, at], tail)) = rest.split_first_chunk::<8>() {
        let (body, next) = tail.split_at(usize::from(n % 40).min(tail.len()));
        rest = next;
        now = now.saturating_add(u64::from(at) * 500);
        if t & 0x80 != 0 {
            event(&mut b, op, [f0, f1, i0, i1]);
            continue;
        }
        let sender = u32::from(t % 4);
        let who = caller(sender, owner_of);
        assert_eq!(
            who,
            [Caller::Other, Caller::Settings, Caller::Shell, Caller::Other][sender as usize]
        );
        let id = u32::from_le_bytes([i0, i1, t, n]);
        let buf = match t & 0x60 {
            0x60 => body.to_vec(),
            _ => {
                frame(u16::from(op % 11), u16::from_le_bytes([f0, f1]), id, &body[..body.len() % 9])
            }
        };
        let mut tx = [0u8; REPLY_MAX];
        let n = busy(&buf, &mut tx);
        assert_eq!((n, word(&tx, HDR_LEN) as i32), (DATA_AT, E_BUSY));
        let before = seen(&b);
        let mut tx = [0xa5u8; REPLY_MAX];
        let n = answer(&mut b, who, &buf, now, &mut tx);
        assert!((DATA_AT..=REPLY_MAX).contains(&n), "a reply of {n} octets");
        assert_eq!((word(&tx, 0), &tx[4..6]), (MAGIC, &VERSION.to_le_bytes()[..]));
        assert_eq!(word(&tx, 16) as usize, n - HDR_LEN, "the length names the rest");
        let status = word(&tx, HDR_LEN) as i32;
        let req = decode(&buf).map(|(r, _)| r);
        if let Ok(r) = req {
            assert_eq!(&tx[6..10], &[r.op.to_le_bytes(), r.flags.to_le_bytes()].concat()[..]);
            assert_eq!(word(&tx, 12), r.request_id);
        }
        let reads = req.is_ok_and(|r| matches!(r.op, OP_HEALTH | OP_LINK | OP_BATTERY));
        match (who, req) {
            (_, Err(_)) => assert_eq!(status, E_INVAL),
            (Caller::Other, Ok(_)) => assert_eq!(status, E_ACCES),
            (Caller::Shell, Ok(_)) if !reads => assert_eq!(status, E_ACCES),
            _ => {}
        }
        if who != Caller::Settings {
            assert_eq!(seen(&b), before, "a read-only caller changed the board");
        }
        if status != E_OK || n == DATA_AT {
            continue;
        }
        let kept = bonds(&b).len();
        match req.map(|r| r.op) {
            Ok(OP_BONDS) => {
                assert!(usize::from(tx[DATA_AT]) <= MAX_BONDS);
                assert_eq!(n, DATA_AT + 1 + BOND_LEN * usize::from(tx[DATA_AT]));
            }
            Ok(OP_BATTERY) => {
                assert_eq!(n, DATA_AT + 1 + 3 * usize::from(tx[DATA_AT]));
                let mut places = tx[DATA_AT + 1..n].chunks(3).map(|l| l[0]);
                assert!(places.all(|p| p == NO_PLACE || usize::from(p) < kept));
            }
            _ => {}
        }
    }
});
