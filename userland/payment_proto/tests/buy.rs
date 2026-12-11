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

//! The two forms of BUY.

use nonos_payment_proto::*;

fn start() -> BuyStart {
    BuyStart { chain_id: 31_337, listing_id: [3; 32], price: 25 }
}

#[test]
fn start_and_confirm_are_told_apart_by_their_first_byte() {
    let s = start().encode();
    assert_eq!((s[0], s.len()), (BUY_START, 1 + 8 + 32 + 16));
    assert_eq!(&s[1..9], &31_337u64.to_le_bytes());
    assert_eq!(parse_buy(&s), Some(Ok(start())));
    let c = BuyConfirm { start: start(), buy_tx: [8; 32] };
    let b = c.encode();
    assert_eq!((b[0], b.len()), (BUY_CONFIRM, s.len() + 32));
    assert_eq!(parse_buy(&b), Some(Err(c)));
    for n in 0..b.len() {
        if n != s.len() {
            assert_eq!(parse_buy(&b[..n]), None, "{n} bytes");
        }
    }
    let mut other = s.clone();
    other[0] = 2;
    assert_eq!(parse_buy(&other), None);
    assert_eq!(OP_BUY, 22);
}
