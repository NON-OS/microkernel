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

//! Only a NOX transfer is a payment: the contract of the token, no ether,
//! exactly `transfer(address,uint256)`.

use nonos_allowance::erc20::{encode, payment, transfer, TRANSFER};

const TOKEN: [u8; 20] = [0x0C; 20];
const TO: [u8; 20] = [0xA1; 20];

#[test]
fn a_transfer_reads_back_as_written() {
    for amount in [0, 1, 10u128.pow(18), u128::MAX] {
        assert_eq!(transfer(&encode(&TO, amount)), Some((TO, amount)));
    }
}

#[test]
fn anything_but_exactly_a_transfer_is_none() {
    let good = encode(&TO, 5);
    let mut other = good;
    other[..4].copy_from_slice(&[0x09, 0x5e, 0xa7, 0xb3]);
    assert_eq!(transfer(&other), None, "approve is not a transfer");
    let mut high = good;
    high[4] = 1;
    assert_eq!(transfer(&high), None, "an address word with high bytes set");
    let mut huge = good;
    huge[36] = 1;
    assert_eq!(transfer(&huge), None, "an amount past u128");
    assert_eq!(transfer(&good[..67]), None);
    assert_eq!(transfer(&[&good[..], &[0]].concat()), None);
    assert_eq!(&good[..4], &TRANSFER);
}

#[test]
fn a_payment_is_to_the_token_with_no_ether() {
    let data = encode(&TO, 5);
    assert_eq!(payment(&TOKEN, &[0; 32], &data, Some(TOKEN)), Some((TO, 5)));
    assert_eq!(payment(&TO, &[0; 32], &data, Some(TOKEN)), None, "another contract");
    let mut ether = [0u8; 32];
    ether[31] = 1;
    assert_eq!(payment(&TOKEN, &ether, &data, Some(TOKEN)), None, "ether alongside");
    assert_eq!(payment(&TOKEN, &[0; 32], &data, None), None, "a chain with no NOX");
}
