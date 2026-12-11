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

//! `sign_token`: fills a missing nonce and sets the token 64-byte tag
//! over its material under the kernel signing key. A token that expires
//! at 0 is refused, as that word means no expiry.

use crate::capabilities::bits::caps_to_bits;

use super::material::{expiry_has_word, mac64, token_material};
use super::nonce::default_nonce;
use super::signing_key::signing_key;
use super::types::CapabilityToken;

/// Sets the tag of `tok`; refuses with no signing key set, and refuses a
/// token that expires at 0, leaving its tag untouched.
pub fn sign_token(tok: &mut CapabilityToken) -> Result<(), &'static str> {
    if !expiry_has_word(tok) {
        return Err("Expiry 0 is the word for no expiry");
    }
    let key = signing_key().ok_or("No signing key")?;
    if tok.nonce == 0 {
        tok.nonce = default_nonce();
    }

    let mat = token_material(tok, caps_to_bits(&tok.permissions));
    tok.signature = mac64(key, &mat);
    Ok(())
}
