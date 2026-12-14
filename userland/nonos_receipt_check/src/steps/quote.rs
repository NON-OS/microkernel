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
//! Step 7, quote: the NONOSATT v5 document parses and its quote verifies,
//! both by nsh_attest, the one parser; its challenge is the chain head L6;
//! replaying its event log gives every quoted PCR it extends, 14 among
//! them; and the log admitted
//! link 5 capsule: its certificate, its verifier and its kind.

use alloc::vec::Vec;

use nonos_receipt::Receipt;
use nsh_attest::consts::REPLAYED_PCRS;
use nsh_attest::log::{replay, Admitted};
use nsh_attest::publish::PUB_MAGIC;
use nsh_attest::{steps, Doc, Refusal};

use super::quote_publish::quote_publish;
use crate::report::{Note, Status};
use crate::why::Why;

const PCR_CAPSULES: u8 = 14;

/// Link 7 is read by its first eight bytes: a publish document (ADR 0003)
/// on its own path, anything else as a machine document.
pub fn quote(r: &Receipt, head: &[u8; 32]) -> (Status, Vec<Note>) {
    if r.quote.document.starts_with(PUB_MAGIC) {
        return quote_publish(r, head);
    }
    let (q, adm) = (&r.quote, &r.admission);
    let fail = |field, why| (Status::Fail { field, why }, Vec::new());
    let doc = match Doc::parse(&q.document) {
        Ok(d) => d,
        Err(r) => return fail("document", Why::Attest(r)),
    };
    // The kernel writes 1, and quotes only a complete registry.
    if !doc.registry_complete {
        return fail("registry_complete", Why::Absent);
    }
    if doc.challenge != head {
        return fail("challenge", Why::Differs);
    }
    if let Err(r) = steps::quote(&doc) {
        return fail("quote", Why::Attest(r));
    }
    let replayed = match replay(doc.log) {
        Ok(r) => r,
        Err(f) => return fail("log", Why::Attest(Refusal::Log(f))),
    };
    // Every PCR the log extends must replay to its quoted value, not 14
    // alone: an event the log carries for another PCR is bound by it too.
    for i in REPLAYED_PCRS {
        if doc.pcr(i) != replayed.pcrs.get(usize::from(i)) {
            return fail(if i == PCR_CAPSULES { "pcr14" } else { "log" }, Why::Differs);
        }
    }
    let kind = Admitted::from_kind(adm.kind());
    let admitted = replayed.capsules.iter().any(|c| {
        c.cert[..] == *adm.cert_digest()
            && c.verifier[..] == *adm.trailer_digest()
            && Some(c.admitted) == kind
    });
    match admitted {
        true => (Status::Pass, Vec::from([Note::RegistryNotCompared])),
        false => fail("admission_event", Why::Absent),
    }
}
