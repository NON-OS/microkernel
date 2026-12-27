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

//! A transfer of the open account, built for the prover: a private
//! payment, the insert of pending notes, or a withdrawal to an account.

use shielded_pool_core::account::Gas;
use shielded_pool_core::keys::Address;
use shielded_pool_core::note::Asset;
use shielded_pool_core::record::Record;
use shielded_pool_core::transfer::{build, plan, Action, Built, Intent, Proved, Speed};
use shielded_pool_core::Error;

use crate::{Call, Session, Stop};

fn refused(e: Error) -> Stop {
    match e {
        Error::Funds => Stop::Funds,
        Error::Address => Stop::Address,
        Error::Range | Error::Unbalanced | Error::Relay => Stop::Amount,
        _ => Stop::Build,
    }
}

impl Session {
    fn built(
        &self,
        asset: &Asset,
        action: Action,
        relay: u64,
        payee: [u8; 20],
    ) -> Result<Built, Stop> {
        let moved = match &action {
            Action::Send { units, .. } | Action::Withdraw { units, .. } => *units,
            Action::Deposit { units, .. } => *units,
            Action::Insert => 1,
        };
        if moved == 0 {
            return Err(Stop::Amount);
        }
        let (keys, view) = self.parts();
        // Private: an input is a note already in the tree, never one this
        // transfer inserts, so a payment in is not tied to the spend.
        let intent = Intent { asset: *asset, action, relay, tip: 0, speed: Speed::Private };
        let planned = plan(view, &intent).map_err(refused)?;
        build(keys, view, &planned, self.pool(), payee).map_err(refused)
    }

    /// A private payment of `units` of `asset` to the `nox1` address `to`,
    /// settled by `sender`, the account that sends the transaction: no
    /// relay is paid, and the pending notes of anyone it can carry go in.
    pub fn send(
        &self,
        to: &str,
        asset: &Asset,
        units: u64,
        sender: [u8; 20],
    ) -> Result<Built, Stop> {
        let to = Address::parse(to).map_err(|_| Stop::Address)?;
        self.built(asset, Action::Send { to, units }, 0, sender)
    }

    /// A transfer that moves no value and inserts the oldest pending notes
    /// of every wallet into the tree (Session::inserts_own): after it those
    /// of this wallet among them can be spent.
    pub fn insert(&self, asset: &Asset, sender: [u8; 20]) -> Result<Built, Stop> {
        self.built(asset, Action::Insert, 0, sender)
    }

    /// A withdrawal of `units` of `asset` to the account `to`, settled by
    /// `sender` in a transaction of its own.
    pub fn withdraw(
        &self,
        to: [u8; 20],
        asset: &Asset,
        units: u64,
        sender: [u8; 20],
    ) -> Result<Built, Stop> {
        self.built(asset, Action::Withdraw { to, units }, 0, sender)
    }

    /// The same withdrawal as an ERC-4337 operation of the pool: the note
    /// pays for its own gas, at most `gas` allows, through the EntryPoint,
    /// and the account that submits it needs no tie to the wallet. The
    /// payee the proof binds is `gas.payee()`, so the operation is valid
    /// only with exactly these gas fields.
    pub fn withdraw_by_operation(
        &self,
        to: [u8; 20],
        asset: &Asset,
        units: u64,
        gas: Gas,
    ) -> Result<Built, Stop> {
        let relay = gas.relay().ok_or(Stop::Amount)?;
        self.built(asset, Action::Withdraw { to, units }, relay, gas.payee())
    }

    /// The call that settles `proved` on the pool, sent by `sender`. The
    /// pool pays relay and tip only to the account that sends the call, so
    /// a transfer that pays either and names another payee is refused.
    pub fn settle(&self, proved: &Proved, sender: [u8; 20]) -> Result<Call, Stop> {
        let rec = Record::decode(&proved.record).map_err(|_| Stop::Build)?;
        if (rec.relay != 0 || rec.tip != 0) && proved.payee != sender {
            return Err(Stop::Build);
        }
        Ok(Call { to: self.pool().address, value: 0, data: proved.settle_call() })
    }
}
