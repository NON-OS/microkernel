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
//! Link 5, admission: the 65-byte PCR 14 event body the kernel extended at
//! spawn, sha256(cert) | sha256(trailer) | kind, and the identity
//! certificate. The kind byte reads whatever it is; the checker step 5
//! holds it to 1..4 and shows it exactly as it is.

use alloc::vec::Vec;

use crate::consts::MAX_CERT;
use crate::error::Error;
use crate::read::Reader;
use crate::write::Writer;

pub const EVENT_BODY_LEN: usize = 65;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Admission {
    pub event_body: [u8; EVENT_BODY_LEN],
    pub cert: Vec<u8>,
}

impl Admission {
    pub fn cert_digest(&self) -> &[u8] {
        &self.event_body[..32]
    }

    pub fn trailer_digest(&self) -> &[u8] {
        &self.event_body[32..64]
    }

    pub fn kind(&self) -> u8 {
        self.event_body[64]
    }

    pub fn read(r: &mut Reader<'_>) -> Result<Admission, Error> {
        Ok(Admission { event_body: r.fixed("event_body")?, cert: r.bytes(MAX_CERT, "cert")? })
    }

    pub fn write(&self, w: &mut Writer) -> Result<(), Error> {
        w.put(&self.event_body);
        w.bytes(&self.cert, MAX_CERT, "cert")
    }
}
