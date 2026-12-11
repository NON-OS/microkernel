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

//! A kept call is read back whole, in pieces a message can carry.

use shield_pool_wallet::Call;
use shield_wire::{field, unhex, Values, BODY_MAX};

use super::{clear, keep, pool_call};

#[test]
fn a_call_of_56_kb_is_read_back_whole_in_pieces_and_gone_after_clear() {
    let _gate = super::super::pool_session::GATE.lock().unwrap_or_else(|e| e.into_inner());
    let data: Vec<u8> = (0..56_321u32).map(|i| (i % 251) as u8).collect();
    let small = Call { to: [0xa0; 20], value: 0, data: vec![1, 2, 3] };
    let big = Call { to: [0x70; 20], value: 7, data: data.clone() };
    let mut v = Values::new();
    keep(&mut v, vec![small, big]).expect("kept");
    let named: Vec<&str> = shield_wire::fields(v.text(), "call").collect();
    assert_eq!(named.len(), 2);
    assert_eq!(named[1], format!("0x{}|7|56321", "70".repeat(20)));

    let (mut read, mut pieces) = (Vec::new(), 0);
    loop {
        let piece = pool_call(&["1", &read.len().to_string()]).expect("a piece");
        assert!(piece.text().len() < BODY_MAX);
        read.extend(unhex(field(piece.text(), "data").expect("data")).expect("hex"));
        pieces += 1;
        if field(piece.text(), "left") == Some("0") {
            break;
        }
    }
    assert_eq!((read, pieces), (data, 10));
    assert!(pool_call(&["2", "0"]).is_err());
    assert!(pool_call(&["1", "56322"]).is_err());
    assert!(pool_call(&["1"]).is_err());
    clear();
    assert!(pool_call(&["0", "0"]).is_err());
}
