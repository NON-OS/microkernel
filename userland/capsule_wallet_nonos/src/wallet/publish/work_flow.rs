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
 * A work listing from the publisher screen: the entry the person opened,
 * the bonded machine they typed, read back by machineOf, and the stake
 * typed as the amount. The hash of the newest release is the content the
 * listing sells, except under the Work mode: there the commerce block,
 * which the hash covers of every release, names the id of the listing, so the
 * listing sells the catalogue entry by its id, the same for every release
 * (nox/package/contracts/spec/INSTALL-GATE.md). Its LISTING Statement is signed here by the keyring
 * (typed-data entry 4), and only then is the List call built for the
 * person to review and sign.
 */

use nonos_marketplace_abi::{listing_id, release_hash, Keccak, MarketplaceEntry, SettleMode};
use nonos_nox_config::{address, Contract, STATEMENT};

use super::binding_flow::why;
use super::kec::Kec;
use super::sign::sign_typed;
use crate::wallet::chain;
use crate::wallet::event::hex_digit::hex_digit;
use crate::wallet::intent::{list_of, Behind, Publisher, Why};
use crate::wallet::state::State;
use crate::wallet::typed::ENTRY_STATEMENT;

/// Why a work listing was refused for its price, kind or stake.
pub const UNPRICED: &str =
    "the market sells it free, once, per use or escrowed, with a stake behind it";

/// Why the listing of a Work sale is not the one its commerce block names.
pub const NOT_ITS_LISTING: &str =
    "its commerce block names another work listing: another machine, entry or salt";

/// The catalogue sells apps; packs are listed from their own artifacts.
const KIND_APP: u8 = 1;

/// A machine id typed as 0x and 64 hex digits, or None.
pub fn machine_id(typed: &str) -> Option<[u8; 32]> {
    let hex = typed.strip_prefix("0x")?.as_bytes();
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        let d = |c: u8| hex_digit(u32::from(c.to_ascii_lowercase()));
        *b = d(hex[2 * i])? << 4 | d(hex[2 * i + 1])?;
    }
    Some(out)
}

/// the words of machineOf: release (ninth) and the index of the newest attestation.
fn attested(m: &[[u8; 32]]) -> Option<([u8; 32], u32)> {
    let n = m.get(2)?;
    let count = u32::from_be_bytes(n[28..].try_into().ok()?);
    (n[..28] == [0; 28] && count > 0).then(|| (m[8], count - 1))
}

pub fn list_call(s: &State, e: &MarketplaceEntry, stake: u128) -> Result<Publisher, &'static str> {
    let chain_id = chain::current().id;
    let p = &s.publisher;
    let machine_id = p.views.machine_id.ok_or("type the bonded machine's id")?;
    let words = p.views.machine.as_deref().ok_or("the machine is not read yet")?;
    let (release, attestation) = attested(words).ok_or("the machine has no attestation")?;
    let newest = e.releases.last().ok_or("the entry has no release")?;
    let content_hash = release_hash(&Kec, newest).ok_or("the newest release is schema 2")?;
    let content_hash = match e.commerce.as_ref().map(|c| c.settle_mode) {
        Some(SettleMode::Work) => listing_id(&Kec, &e.publisher_pubkey, &e.listing_id),
        _ => content_hash,
    };
    let settlement = address(chain_id, Contract::Settlement)
        .map_err(|_| "no work settlement on this network yet")?;
    let behind = Behind {
        machine_id,
        release,
        attestation,
        content_hash,
        claim_hash: [0; 32],
        stake,
        salt: Kec.keccak256(e.listing_id.as_bytes()),
    };
    let me = &s.acct.address;
    let (listing, statement) = list_of(&Kec, e, me, KIND_APP, &behind, chain_id, &settlement)
        .map_err(|w| match w {
            Why::Entry(r) => why(r),
            Why::NotItsListing => NOT_ITS_LISTING,
            _ => UNPRICED,
        })?;
    let sig = sign_typed(s, ENTRY_STATEMENT, &STATEMENT, &statement.words(), chain_id)?;
    Ok(Publisher::List { listing, statement, sig })
}
