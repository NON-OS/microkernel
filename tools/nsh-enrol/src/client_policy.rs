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

//! Signing an `nsh-client-policy/1` file with the fleet policy key, and
//! opening it as a client pinned to that key would: a file a client would
//! refuse is never returned (docs/nsh/nsh-v1-client-policy.md).

use nsh_attest::policy::file::{encode_body, open, Contents};
use nsh_crypto::{labelled, Label};

use crate::{AuthorityKey, Error};

/// The signed file for `c`, signed by `key`, which must be `c.signer`.
/// Refused when a count does not fit its field, when `key` is not the
/// signer, or when the signed file does not open under the key id of
/// `key` with every client check.
pub fn client_policy(c: &Contents<'_>, key: &AuthorityKey) -> Result<Vec<u8>, Error> {
    if *c.signer.id() != key.id() {
        return Err(Error::Value("client policy: the signer is another key"));
    }
    let body = encode_body(c).ok_or(Error::Value("client policy: a list is too long"))?;
    let file = [&body[..], &key.sign(&labelled(Label::ClientPolicy, &body))?[..]].concat();
    match open(&file, &key.id(), c.serial) {
        Ok(_) => Ok(file),
        Err(e) => Err(Error::ClientPolicy(e)),
    }
}
