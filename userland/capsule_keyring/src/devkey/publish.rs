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
//! A publish, apart from the calls around it: the proposal checked and
//! summed, the person asked, and only on a yes the listing sealed by the
//! developer key (nonos_dev_listing::seal).

use alloc::string::String;
use alloc::vec::Vec;

use nonos_dev_listing::{seal, summary, Refusal};
use nonos_ed25519::{sign, KeyPair};

#[derive(Debug, PartialEq, Eq)]
pub enum Why {
    Listing(Refusal),
    Consent,
}

/// What was asked: the app, its release and the digest of the proposal.
pub struct Asked {
    pub app: String,
    pub release: String,
    pub digest: [u8; 32],
}

pub fn publish(
    doc: &[u8],
    key: &KeyPair,
    serial: u64,
    at_ms: u64,
    consent: impl FnOnce(&Asked) -> bool,
) -> (Option<Asked>, Result<Vec<u8>, Why>) {
    let asked = match summary(doc, key.public) {
        Ok((app, release, digest)) => Asked { app, release, digest },
        Err(r) => return (None, Err(Why::Listing(r))),
    };
    if !consent(&asked) {
        return (Some(asked), Err(Why::Consent));
    }
    let sealed = seal(doc, key.public, serial, at_ms, |m| sign(key, m).to_bytes());
    (Some(asked), sealed.map_err(Why::Listing))
}
