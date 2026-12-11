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

//! The flow of BUY START: no reads, then GAS, then approve and buy.

use nonos_nox_meter::flow::{Ask, Contracts, Flow, Next, Work};
use nonos_nox_meter::MeterError;
use nonos_payment_proto::BuyStart;
use nonos_settle_proto::Gas;

use super::fixture::{gas, state, CHAIN, NOW, NOX, SETTLEMENT};

const AT: Contracts = Contracts { nox: NOX, settlement: SETTLEMENT, pool: [0; 20] };

#[test]
fn a_buy_asks_gas_then_signs_approve_and_buy() {
    let b = BuyStart { chain_id: CHAIN, listing_id: [2; 32], price: 25_000 };
    let (mut f, first) = Flow::begin(Work::Buy(b));
    assert_eq!(first, Next::Ask(Ask::Gas));
    assert!(Work::Buy(b).reads().is_empty());
    let g = Gas { balance: 310_000 * 10, ..gas() };
    match f.on_gas(&g, &state(), (&AT, NOW)) {
        Ok(Next::Sign(txs)) => {
            assert_eq!((txs.len(), txs[0].to, txs[1].to), (2, NOX, SETTLEMENT));
            assert_eq!(txs[1].nonce, txs[0].nonce + 1);
        }
        other => panic!("{other:?}"),
    }
    let (mut poor, _) = Flow::begin(Work::Buy(b));
    let short = Gas { balance: 1, ..gas() };
    assert_eq!(poor.on_gas(&short, &state(), (&AT, NOW)), Err(MeterError::NoGas));
}
