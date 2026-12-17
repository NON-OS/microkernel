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

//! The light client: from one beacon block root the image trusts, the sync
//! committee of each period is learned only from an update the committee
//! before it signed, and only finalized headers move the store forward. A
//! beacon node can withhold updates, so the store stands still; it cannot
//! make the store follow a header two thirds of the committee did not sign.

use crate::committee::SyncCommittee;
use crate::domain::period;
use crate::error::LightError;
use crate::gindex::CURRENT_SYNC_COMMITTEE;
use crate::header::LightHeader;
use crate::signed::signed;
use crate::ssz::branch;
use crate::update::{Bootstrap, Update};

pub struct Store {
    finalized: LightHeader,
    current: SyncCommittee,
    next: Option<SyncCommittee>,
}

impl Store {
    /// The store at the block whose root the caller trusts.
    pub fn bootstrap(trusted_root: &[u8; 32], b: Bootstrap) -> Result<Store, LightError> {
        let holds = branch(
            b.committee.root(),
            &b.committee_branch,
            CURRENT_SYNC_COMMITTEE,
            &b.header.beacon.state_root,
        );
        if b.header.beacon.root() != *trusted_root || !b.header.holds_execution() || !holds {
            return Err(LightError::Branch);
        }
        Ok(Store { finalized: b.header, current: b.committee, next: None })
    }

    pub fn finalized(&self) -> &LightHeader {
        &self.finalized
    }

    /// The attested header of `u`, once its signature and branches hold and
    /// it is no older than the finalized header of the store.
    pub fn attested<'a>(&self, u: &'a Update) -> Result<&'a LightHeader, LightError> {
        signed(&self.finalized, &self.current, self.next.as_ref(), u)?;
        if u.attested.beacon.slot < self.finalized.beacon.slot {
            return Err(LightError::Order);
        }
        Ok(&u.attested)
    }

    /// Moves the store to the finalized header of `u`, which must be newer,
    /// and in the period of the store or the one after.
    pub fn apply(&mut self, u: Update) -> Result<(), LightError> {
        signed(&self.finalized, &self.current, self.next.as_ref(), &u)?;
        let store_period = period(self.finalized.beacon.slot);
        let finalized_period = period(u.finalized.beacon.slot);
        // A next committee counts only from a state of the finalized period:
        // it is then the committee of the period after that one.
        let next = match u.next {
            Some((c, _)) if period(u.attested.beacon.slot) == finalized_period => Some(c),
            _ => None,
        };
        // An update no newer may still teach the next committee, or a store
        // bootstrapped at the finalized slot of an update could never rotate.
        let teaches = self.next.is_none() && next.is_some() && finalized_period == store_period;
        if u.finalized.beacon.slot < self.finalized.beacon.slot
            || (u.finalized.beacon.slot == self.finalized.beacon.slot && !teaches)
        {
            return Err(LightError::Order);
        }
        if finalized_period == store_period {
            match (&self.next, next) {
                (Some(known), Some(c)) if *known != c => return Err(LightError::Committee),
                (None, Some(c)) => self.next = Some(c),
                _ => {}
            }
        } else if Some(finalized_period) == store_period.checked_add(1) {
            let Some(rotated) = self.next.take() else { return Err(LightError::Period) };
            self.current = rotated;
            self.next = next;
        } else {
            return Err(LightError::Period);
        }
        self.finalized = u.finalized;
        Ok(())
    }
}
