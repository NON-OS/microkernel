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

//! `verify_token`: recomputes the tag of a token under the signing key and
//! compares it in constant time, false when no key is set and false for a
//! token that expires at 0, which no tag stands for.

use crate::capabilities::bits::caps_to_bits;
use crate::crypto::util::constant_time::ct_eq_64;

use super::material::{expiry_has_word, mac64, token_material};
use super::signing_key::signing_key;
use super::types::CapabilityToken;

/// True only when a signing key is set, the expiry has its own word and
/// the tag equals the one the key gives over the material.
pub fn verify_token(tok: &CapabilityToken) -> bool {
    if !expiry_has_word(tok) {
        return false;
    }
    let Some(key) = signing_key() else {
        return false;
    };

    let mat = token_material(tok, caps_to_bits(&tok.permissions));
    let computed = mac64(key, &mat);
    ct_eq_64(&computed, &tok.signature)
}
