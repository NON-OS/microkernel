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
//! The seal of a publish the person approved on the kernel strip: the kept
//! proposal checked strictly once more and sealed by the developer key
//! (nonos_dev_listing::seal), or the reason it is not a listing of this key.

use alloc::vec::Vec;

use nonos_dev_listing::{seal, summary, Refusal};
use nonos_ed25519::{sign, KeyPair};

pub fn publish(doc: &[u8], key: &KeyPair, serial: u64, at_ms: u64) -> Result<Vec<u8>, Refusal> {
    summary(doc, key.public)?;
    seal(doc, key.public, serial, at_ms, |m| sign(key, m).to_bytes())
}
