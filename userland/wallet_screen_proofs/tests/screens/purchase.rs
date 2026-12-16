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

//! A purchase the store named, as the wallet holds it once the market
//! answered: an escrowed package on mainnet, at each of its steps.

use nonos_payment_proto::{DeliveredMade, Names, OrderMade, OrderStatus};
use wallet_screen_proofs::wallet::order::buy::Buy;
use wallet_screen_proofs::wallet::order::intake::{Pending, Step};
use wallet_screen_proofs::wallet::order::read::Named;
use wallet_screen_proofs::wallet::order::terms::asked::Record;
use wallet_screen_proofs::wallet::order::terms::shown::{unread, Unread};

const MAINNET: u64 = 1;

fn buy() -> Buy {
    Buy {
        chain_id: MAINNET,
        listing_id: [1; 32],
        release_id: [2; 32],
        bond_id: [3; 32],
        payee: [0x55; 20],
        amount: 4_000_000_000_000_000_000,
        chunk_root: [6; 32],
        content_len: 70_000,
        url: b"https://agent.example/escrow".to_vec(),
    }
}

fn purchase(step: Step) -> Box<Pending> {
    let Unread { fees, guard, .. } = unread();
    let names = Names {
        chain_id: MAINNET,
        listing: b"community.notes".to_vec(),
        release: b"notes@1".to_vec(),
    };
    let record = Record { title: b"Notes".to_vec(), release: b"notes@1".to_vec() };
    Box::new(Pending {
        names,
        read: Ok(Named::Escrow(buy())),
        reading: None,
        record: Some(record),
        guard,
        armed: false,
        fees,
        watch: Default::default(),
        delivery: Default::default(),
        form: Default::default(),
        held: Default::default(),
        step,
        refund_to: [0x44; 20],
        escrow: None,
    })
}

pub fn consent() -> Box<Pending> {
    purchase(Step::Consent)
}

pub fn funding() -> Box<Pending> {
    let made = OrderMade { order_id: [0xCC; 32], deposit: [0xDD; 20], terms: [[0; 32]; 14] };
    purchase(Step::Fund(Box::new(made)))
}

/// Funded and delivered: the escrow says delivered and the meter checked
/// the package, whole or with the chunk that failed.
pub fn delivered(made: DeliveredMade) -> Box<Pending> {
    let mut p = funding();
    p.watch.status = Some(OrderStatus {
        state: 2,
        funded: 4_000_000_000_000_000_000,
        pending: 0,
        extra: 0,
        plain: true,
    });
    p.delivery.made = Some(made);
    p
}

pub fn failed() -> Box<Pending> {
    purchase(Step::Failed("The market no longer sells this release."))
}
