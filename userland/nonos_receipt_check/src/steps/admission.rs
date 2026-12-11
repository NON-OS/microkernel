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
//! Step 5, admission: the first 32 bytes of the event body are SHA-256 of the
//! certificate, its kind byte is 1, 2, 3 or 4, shown exactly as it is, and
//! with the trailer of the bundle, SHA-256 of it is the verifier digest. A kind
//! 4 admission is a local build and never reported as vendor.

use alloc::vec::Vec;

use nonos_hash::sha256;
use nonos_receipt::{Admission, Attachments};

use crate::report::{Note, Status};
use crate::why::Why;

pub fn admission(adm: &Admission, a: &Attachments) -> (Status, Vec<Note>) {
    let fail = |field, why| (Status::Fail { field, why }, Vec::new());
    if sha256(&adm.cert)[..] != *adm.cert_digest() {
        return fail("cert", Why::Differs);
    }
    let kind = adm.kind();
    if !(1..=4).contains(&kind) {
        return fail("kind", Why::OutOfRange(u64::from(kind)));
    }
    let mut notes = Vec::from([Note::AdmissionKind(kind)]);
    match &a.trailer {
        Some(t) if sha256(t)[..] != *adm.trailer_digest() => return fail("trailer", Why::Differs),
        Some(_) => {}
        None => notes.push(Note::TrailerNotGiven),
    }
    (Status::Pass, notes)
}
