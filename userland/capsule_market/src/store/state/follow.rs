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
//! A release of a local listing that the chain names and settle fetched,
//! added to that listing without a fresh index from its publisher. The
//! caller has proven the registry row and the release hash; the store asks
//! the one thing the chain cannot: that the listing key signed the release.
//! A release followed is held this boot only and found again on the next.

use nonos_marketplace_abi::limits::MAX_RELEASES;
use nonos_marketplace_abi::{
    release_signing_bytes, CapsuleRelease, MarketplaceEntry, ValidationStatus,
};

use super::Store;
use crate::verify::{Verdict, Verifier};

/// Why a followed release was not added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotFollowed {
    /// No local listing has that id.
    NoListing,
    /// The listing holds a release of that id already.
    Held,
    /// The listing holds `MAX_RELEASES` releases.
    Full,
    /// The listing key did not sign it, or it claims a validation.
    Refused,
}

impl Store {
    /// The listings published on this machine, the ones followed.
    pub fn local_entries(&self) -> impl Iterator<Item = &MarketplaceEntry> {
        self.local.iter().flat_map(|a| a.index.entries.iter())
    }

    pub fn follow_release<V: Verifier>(
        &mut self,
        listing_id: &str,
        release: CapsuleRelease,
        verifier: &V,
    ) -> Result<(), NotFollowed> {
        let (kept, at) = self
            .local
            .iter_mut()
            .find_map(|a| {
                let at = a.index.entries.iter().position(|e| e.listing_id == listing_id)?;
                Some((a, at))
            })
            .ok_or(NotFollowed::NoListing)?;
        let flat: usize =
            kept.index.entries.iter().take(at.saturating_add(1)).map(|e| e.releases.len()).sum();
        let entry = kept.index.entries.get_mut(at).ok_or(NotFollowed::NoListing)?;
        if entry.releases.iter().any(|r| r.release_id == release.release_id) {
            return Err(NotFollowed::Held);
        }
        if entry.releases.len() >= MAX_RELEASES as usize {
            return Err(NotFollowed::Full);
        }
        let signed = verifier.verify(
            &release_signing_bytes(&release),
            &release.publisher_signature,
            &entry.publisher_pubkey,
        ) == Verdict::Accepted;
        let validated = release.validation.status == ValidationStatus::Validated;
        if !signed || validated || flat > kept.publisher_signature_verified.len() {
            return Err(NotFollowed::Refused);
        }
        entry.releases.push(release);
        kept.publisher_signature_verified.insert(flat, true);
        if self.trusted.contains(&kept.index.operator_pubkey) {
            super::trust::vouch(kept);
        }
        Ok(())
    }
}
