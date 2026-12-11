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

//! A record taken from another machine: decoded within its bounds, both
//! signatures over DOMAIN and its signed part, its expiry against now and
//! its kind longest life, and a listing or tombstone id against its
//! the key of the publisher. Any failure refuses the record whole.

use crate::decode::decode;
use crate::encode::message;
use crate::error::Error;
use crate::layout::{ED25519_SIG, HELLO_LIFE_MS, LISTING_LIFE_MS};
use crate::listing_id::listing_id;
use crate::record::{Body, Record};

pub fn verify(bytes: &[u8], now_ms: u64) -> Result<Record, Error> {
    let (r, signed) = decode(bytes)?;
    let msg = message(&bytes[..signed]);
    let ed: &[u8; 64] = bytes[signed..signed + ED25519_SIG].try_into().map_err(|_| Error::Length)?;
    let ml = bytes[signed + ED25519_SIG..].try_into().map_err(|_| Error::Length)?;
    let ed_ok = nonos_ed25519::verify(&r.publisher.ed25519, &msg, &nonos_ed25519::Signature::from_bytes(ed));
    if !ed_ok || !nonos_mldsa65::verify(&r.publisher.mldsa65, &msg, ml) {
        return Err(Error::Signature);
    }
    let life = match r.body {
        Body::Hello { .. } => HELLO_LIFE_MS,
        _ => LISTING_LIFE_MS,
    };
    if r.expiry_ms <= now_ms || r.expiry_ms - now_ms > life {
        return Err(Error::Expired);
    }
    if let Body::Listing { app_id, listing_id: id, .. } | Body::Tombstone { app_id, listing_id: id } = &r.body {
        if *id != listing_id(&r.publisher.ed25519, app_id) {
            return Err(Error::ListingId);
        }
    }
    Ok(r)
}
