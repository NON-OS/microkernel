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

//! Step 7 on the publish path (ADR 0003, verifier rows a to f): link 7 is
//! a publish document. It speaks for a local start alone, of a receipt of
//! the one shape a build writes, whose head it names and whose developer
//! key it binds; its key is by its own name a publish key of the owner.
//! The step passes with a note that says what it cannot: that a TPM holds
//! the key.

use alloc::vec::Vec;

use nonos_receipt::{build_shape, BuildValues, Receipt, KIND_LOCAL};
use nsh_attest::publish::{check_publish, Publish};

use crate::report::{Note, Status};
use crate::why::Why;

/// Rows a to f over the receipt `r` whose head the checker computed.
pub fn quote_publish(r: &Receipt, head: &[u8; 32]) -> (Status, Vec<Note>) {
    let fail = |field, why| (Status::Fail { field, why }, Vec::new());
    let p = match Publish::parse(&r.quote.document) {
        Ok(p) => p,
        Err(e) => return fail("document", Why::Attest(e)),
    };
    if r.admission.kind() != KIND_LOCAL || !r.admission.cert.is_empty() {
        return fail("kind", Why::Differs);
    }
    let mut trailer_digest = [0u8; 32];
    trailer_digest.copy_from_slice(r.admission.trailer_digest());
    let v = BuildValues {
        elf_digest: r.build.elf_digest,
        tree_hash: r.build.tree_hash,
        recipe_digest: r.build.recipe_digest,
        trailer_digest,
    };
    let mut built = r.clone();
    built.quote.document.clear();
    if build_shape(&v) != built {
        return fail("shape", Why::Differs);
    }
    if p.head != head {
        return fail("challenge", Why::Differs);
    }
    if let Err(e) = check_publish(&p) {
        return fail("quote", Why::Attest(e));
    }
    let note = Note::QuotedAtPublish { pcr8: *p.pcr8, pcr9: *p.pcr9 };
    (Status::Pass, Vec::from([note]))
}

/// The developer key a passed publish document binds, or None for any
/// other link 7: the release check holds it to the key of the listing.
pub fn publisher(r: &Receipt) -> Option<[u8; 32]> {
    Publish::parse(&r.quote.document).ok().map(|p| *p.app_key)
}
