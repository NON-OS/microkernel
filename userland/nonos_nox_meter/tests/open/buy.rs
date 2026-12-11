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

//! BUY: a paid install bought by the meter: approve then buy at its next two
//! nonces, the buy calldata the work contracts' own, and PURCHASED kept
//! only when it is this meter purchase of this listing, paid outright.

use super::host::keccak;
use nonos_nox_meter::buy::{bought, buy_plan};
use nonos_nox_meter::MeterError;
use nonos_payment_proto::BuyStart;
use nonos_settle_proto::{Gas, Purchased};

const NOX: [u8; 20] = [0x0a; 20];
const SETTLEMENT: [u8; 20] = [0xe7; 20];
const METER: [u8; 20] = [0xaa; 20];

fn start() -> BuyStart {
    BuyStart { chain_id: 31_337, listing_id: [2; 32], price: 25_000 }
}

/// Enough ETH for both at a fee cap of 10.
fn gas() -> Gas {
    Gas { balance: 310_000 * 10, tx_nonce: 7, max_fee_per_gas: 10, max_priority_fee_per_gas: 2 }
}

fn event() -> Purchased {
    Purchased {
        order_id: [9; 32],
        listing_id: [2; 32],
        buyer: METER,
        price: 25_000,
        escrowed: false,
    }
}

#[test]
fn approve_then_buy_at_the_next_two_nonces() {
    let p = buy_plan(&start(), &NOX, &SETTLEMENT, &gas()).unwrap();
    assert_eq!((p.approve.to, p.approve.nonce, p.approve.gas), (NOX, 7, 60_000));
    assert_eq!((p.buy.to, p.buy.nonce, p.buy.gas, p.buy.value), (SETTLEMENT, 8, 250_000, 0));
    assert_eq!(&p.approve.data[16..36], &SETTLEMENT);
    assert_eq!(p.buy.data[..4], keccak(b"buy(bytes32,uint256)")[..4]);
    assert_eq!(&p.buy.data[4..36], &[2; 32]);
    assert_eq!(&p.buy.data[36..], &[[0u8; 30].as_slice(), &25_000u16.to_be_bytes()].concat()[..]);
}

#[test]
fn a_zero_price_short_gas_or_fees_past_the_caps_are_refused() {
    let zero = BuyStart { price: 0, ..start() };
    assert_eq!(buy_plan(&zero, &NOX, &SETTLEMENT, &gas()).err(), Some(MeterError::Mismatch));
    let short = Gas { balance: 310_000 * 10 - 1, ..gas() };
    assert_eq!(buy_plan(&start(), &NOX, &SETTLEMENT, &short).err(), Some(MeterError::NoGas));
    let steep = Gas { max_fee_per_gas: 1_001_000_000_000, ..gas() };
    assert_eq!(buy_plan(&start(), &NOX, &SETTLEMENT, &steep).err(), Some(MeterError::NoGas));
}

#[test]
fn only_this_meters_outright_purchase_confirms() {
    let b = bought(&start(), &METER, &event()).unwrap();
    assert_eq!((b.order_id, b.price), ([9; 32], 25_000));
    let others = [
        Purchased { buyer: [0xbb; 20], ..event() },
        Purchased { listing_id: [3; 32], ..event() },
        Purchased { price: 24_999, ..event() },
        Purchased { escrowed: true, ..event() },
    ];
    for ev in others {
        assert_eq!(bought(&start(), &METER, &ev), Err(MeterError::Mismatch), "{ev:?}");
    }
}
