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

/*
 * The chain views the rows of the publisher screen wait on, read by settle
 * READ for an entry that is that of this account: bondOf (30) greys Withdraw
 * the bond until it unlocks (Q6), credit (35) the credit of the Bond at 0
 * (Q7); MIN_BOND (33) and NOX allowance (2) build the bond (Q1, Q2).
 * The machineOf of a typed machine (81) comes first, since the retired bond
 * views do not answer on the work contracts, and it lights the work
 * listing. A row whose view has not answered stays greyed: none is guessed.
 */

use alloc::vec::Vec;

use nonos_marketplace_abi::{Keccak, MarketplaceEntry};
use nonos_nox_config::{address, Contract};
use nonos_settle_proto::Read;

use crate::wallet::intent::{landed_read, unbond_of, Publisher};

#[derive(Default)]
pub struct Views {
    pub chain_id: u64,
    pub account: [u8; 20],
    pub bond: Option<Vec<[u8; 32]>>,
    pub credit: Option<[u8; 32]>,
    /// credit(me) on NoxWorkSettlement and on NoxChunkEscrow, read only
    /// where each is deployed: the sale and escrow proceeds to withdraw.
    pub sale_credit: Option<[u8; 32]>,
    pub escrow_credit: Option<[u8; 32]>,
    pub min_bond: Option<[u8; 32]>,
    pub allowance: Option<[u8; 32]>,
    /// The machine typed, and the twelve words once of machineOf read for it.
    pub machine_id: Option<[u8; 32]>,
    pub machine: Option<Vec<[u8; 32]>>,
    pub next_ms: u64,
}

impl Views {
    /// Return the cached values only for the account and network that requested them.
    pub fn for_account(&self, chain: u64, account: &[u8; 20]) -> Option<&Self> {
        (self.chain_id == chain && self.account == *account).then_some(self)
    }

    /// The first view not yet read, as a READ; None once all are in, or
    /// for an entry that is not that of this account.
    pub fn next(
        &self,
        k: &impl Keccak,
        e: &MarketplaceEntry,
        me: &[u8; 20],
        now_ms: u64,
    ) -> Option<Read> {
        if now_ms < self.next_ms || me != &self.account {
            return None;
        }
        let at = |c| address(self.chain_id, c).ok();
        let read = |p: &Publisher| landed_read(k, p, me, &at);
        let (view, args) = match self.machine_id {
            Some(id) if self.machine.is_none() => (81, Vec::from([id])),
            _ if self.bond.is_none() => read(unbond_of(k, e, me).ok()?.first()?)?,
            _ if self.credit.is_none() => read(&Publisher::WithdrawBondCredit { to: *me })?,
            _ if self.min_bond.is_none() => (33, Vec::new()),
            // allowance(me, Bond): the read names the spender, not an amount.
            _ if self.allowance.is_none() => {
                read(&Publisher::Approve { spender: Contract::PublisherBond, amount: 0 })?
            }
            _ if self.sale_credit.is_none() && at(Contract::Settlement).is_some() => {
                read(&Publisher::WithdrawSaleCredit { to: *me })?
            }
            _ if self.escrow_credit.is_none() && at(Contract::Escrow).is_some() => {
                read(&Publisher::WithdrawEscrowCredit { to: *me })?
            }
            _ => return None,
        };
        Some(Read { chain_id: self.chain_id, view, args })
    }

    /// The words `view` answered; a one-word view takes exactly one.
    /// Whether they were taken.
    pub fn took(&mut self, view: u16, words: Vec<[u8; 32]>) -> bool {
        let one = <[[u8; 32]; 1]>::try_from(words.as_slice()).ok().map(|[w]| w);
        let sized = match view {
            30 => Some((&mut self.bond, 5)),
            81 => Some((&mut self.machine, 12)),
            _ => None,
        };
        if let Some((field, count)) = sized {
            *field = (words.len() == count).then_some(words);
            return field.is_some();
        }
        match view {
            35 => self.credit = one,
            15 => self.sale_credit = one,
            22 => self.escrow_credit = one,
            33 => self.min_bond = one,
            2 => self.allowance = one,
            _ => return false,
        }
        one.is_some()
    }
}
