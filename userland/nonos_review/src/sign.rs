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

//! Signing a review with the review key of this machine. Only the service
//! that holds the key calls this; a window never holds it.

use alloc::vec::Vec;

use nonos_ed25519::{sign as ed_sign, KeyPair};

use crate::consts::SIGN_DOMAIN;
use crate::record::Review;
use crate::refused::Refused;

/// The signed record of `review`, whose key must be the public half of `kp`.
pub fn sign(review: &Review, kp: &KeyPair) -> Result<Vec<u8>, Refused> {
    if review.key != kp.public {
        return Err(Refused::Signature);
    }
    let mut out = review.unsigned()?;
    let sig = ed_sign(kp, &[&SIGN_DOMAIN[..], &out].concat());
    out.extend_from_slice(&sig.to_bytes());
    Ok(out)
}
