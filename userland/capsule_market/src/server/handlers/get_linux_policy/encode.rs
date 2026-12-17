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

//! What `OP_GET_LINUX_POLICY` answers for one release (I-C5, the plan): the
//! policy and the two keys the install role checks it against, only when
//! the policy gate passes as Valid and the release is install ready, which
//! holds both signatures; nothing for a vendor program or a listing that is
//! not Linux; a refusal otherwise.

extern crate alloc;

use alloc::boxed::Box;

use nonos_market_proto::{LinuxPolicy, MARKET_ARG_LEN};
use nonos_marketplace_abi::{listing_id, policy_verdict, release_id, PolicyVerdict};
use nonos_marketplace_abi::{CapsuleRelease, MarketplaceEntry, POLICY_LEN};

use crate::chain_hosts::Host;
use crate::install_ready::{ready, Trust};

/// Whether the index and the publisher signature of this release verified: a
/// policy nobody signed is not the box of the publisher, and one for a release
/// readiness refuses is no box anything installs in.
pub(super) fn encode(
    entry: &MarketplaceEntry,
    rel: &CapsuleRelease,
    index_signed: bool,
    publisher_signed: bool,
) -> LinuxPolicy {
    match policy_verdict(&Host, entry, rel) {
        PolicyVerdict::NotLinux | PolicyVerdict::Vendor => LinuxPolicy::NoPolicy,
        PolicyVerdict::Valid
            if ready(Trust::signed(index_signed, rel), entry, rel, publisher_signed, false) =>
        {
            arg(entry, rel).unwrap_or(LinuxPolicy::Refused)
        }
        _ => LinuxPolicy::Refused,
    }
}

/// argv m bytes, and the listed arguments after the policy, if any.
fn arg(entry: &MarketplaceEntry, rel: &CapsuleRelease) -> Option<LinuxPolicy> {
    let (policy, args) = rel.ext.as_ref()?.guest_policy.split_first_chunk::<POLICY_LEN>()?;
    let listing = listing_id(&Host, &entry.publisher_pubkey, &entry.listing_id);
    let release = release_id(&Host, &listing, &rel.release_id);
    let mut m = Box::new([0u8; MARKET_ARG_LEN]);
    let (p, keys) = m.split_at_mut(POLICY_LEN);
    let (l, r) = keys.split_at_mut(32);
    p.copy_from_slice(policy);
    l.copy_from_slice(&listing);
    r.copy_from_slice(&release);
    Some(LinuxPolicy::Policy(m, args.to_vec()))
}
