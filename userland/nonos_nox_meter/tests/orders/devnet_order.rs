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

//! An ORDER_NEW on the devnet (chain 31337). tests/fixtures/escrow_order_devnet.txt
//! holds the devnet NoxChunkEscrow and its FORWARDER_INITCODE_HASH(), the
//! hash nonos_nox_config pins for the devnet (escrow_pins.rs). The plan
//! derives the order id and deposit address with nonos_nox_chunks, and the
//! fixture holds them; nox/vyper/tests/test_escrow_pins.py deploys the
//! devnet set, holds the hash equal to the pinned one, the deposit address
//! equal to depositAddress(orderId) of the escrow, and funds the order with
//! fundFrom from NOX sent to that address. A hash one bit off derives
//! another address, which the read of depositAddress refuses.

use nonos_nox_config::{address, Contract, MAINNET};
use nonos_nox_meter::flow::{Flow, Next, Work};
use nonos_nox_meter::orders::{order_plan, Order};
use nonos_nox_meter::MeterError;
use nonos_payment_proto::{OrderMade, OrderNew};

use super::fixture::{new, SALT};
use super::host::Host;
use super::ret::word;

const FIXTURE: &str = include_str!("../fixtures/escrow_order_devnet.txt");
const DEVNET: u64 = 31_337;
const NOW: u64 = 1_800_000_000;
const DEADLINE: u64 = NOW + 2 * 86_400;
const AMOUNT: u128 = 25_000_000_000_000_000_000;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn line(name: &str) -> Vec<u8> {
    let v = FIXTURE.lines().find_map(|l| l.strip_prefix(name).and_then(|r| r.strip_prefix(' ')));
    let v = v.unwrap_or_else(|| panic!("no {name} line"));
    (0..v.len() / 2).map(|i| u8::from_str_radix(&v[2 * i..2 * i + 2], 16).unwrap()).collect()
}

/// The devnet escrow and the pinned FORWARDER_INITCODE_HASH() there.
fn pinned() -> ([u8; 20], [u8; 32]) {
    (line("escrow").try_into().unwrap(), line("forwarder_initcode_hash").try_into().unwrap())
}

fn request() -> OrderNew {
    OrderNew { chain_id: DEVNET, ..new(DEADLINE, AMOUNT) }
}

/// The plan on the devnet escrow under `hash`; NOX is the forked mainnet token.
fn plan(hash: &[u8; 32]) -> Order {
    let nox = address(MAINNET, Contract::NoxToken).unwrap();
    order_plan(&Host, &request(), (&nox, &pinned().0, hash), SALT, NOW).unwrap()
}

/// ORDER_NEW run to its end on `o`, the escrow answering `deposit` to
/// depositAddress(orderId). The devnet has no amount policy, so no paused().
fn run(o: Order, deposit: [u8; 20]) -> Result<Next, MeterError> {
    let (mut f, _) = Flow::begin(Work::OrderNew(o));
    f.on_view(vec![word(&deposit)])
}

#[test]
fn the_fixture_is_the_order_the_meter_plans_on_the_devnet() {
    let (escrow, hash) = pinned();
    let o = plan(&hash);
    let terms: Vec<u8> = o.terms.iter().flatten().copied().collect();
    let want = format!(
        "escrow {}\nforwarder_initcode_hash {}\nnow {NOW}\namount {AMOUNT}\nterms {}\norder {}\n\
         deposit {}\n",
        hex(&escrow),
        hex(&hash),
        hex(&terms),
        hex(&o.order_id),
        hex(&o.deposit)
    );
    assert_eq!(FIXTURE, want, "regenerate the fixture from this output:\n{want}");
}

#[test]
fn the_devnet_escrow_deposit_address_keeps_the_order() {
    let o = plan(&pinned().1);
    let chain: [u8; 20] = line("deposit").try_into().unwrap();
    let made = OrderMade { order_id: o.order_id, deposit: o.deposit, terms: o.terms };
    assert_eq!(run(o, chain), Ok(Next::Keep(Box::new(o), made.encode())));
}

#[test]
fn a_forwarder_initcode_hash_one_bit_off_is_refused() {
    let chain: [u8; 20] = line("deposit").try_into().unwrap();
    let mut wrong = pinned().1;
    wrong[31] ^= 1;
    let o = plan(&wrong);
    assert_ne!(o.deposit, chain, "another hash, another CREATE2 address");
    assert_eq!(o.order_id, plan(&pinned().1).order_id, "the id does not take the hash");
    assert_eq!(run(o, chain), Err(MeterError::Untrusted));
}
