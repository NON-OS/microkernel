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
//! The install gate the Agora runs before every install: a receipt is
//! admitted only when every step of §4 passes and its ELF is the one about
//! to be installed. Anything else is refused with the step that failed,
//! never installed with a warning.

use nonos_receipt::{Bundle, Link};

use crate::check::check;
use crate::report::Status;
use crate::strict::Mode;
use crate::why::Why;

/// What an admitted receipt says, for the install record and its seal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Admitted {
    pub receipt_id: [u8; 32],
    /// The admission kind, exactly as link 5 carries it.
    pub kind: u8,
    /// Axioms beyond the standard three, shown beside the seal.
    pub extra_axioms: u32,
    /// The trailer digest of link 5: SHA-256 of the v5 trailer admitted.
    pub trailer_digest: [u8; 32],
    /// The developer key a publish document in link 7 binds; None for a
    /// machine document, which binds none.
    pub publisher: Option<[u8; 32]>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Refused {
    /// A step of §4 failed.
    Step { link: Link, field: &'static str, why: Why },
    /// Every step passed, for another program than the one being installed.
    OtherElf,
}

/// Admit `receipt` (a receipt or a proof bundle) for an ELF whose BLAKE3
/// is `elf_digest`.
pub fn admit(receipt: &[u8], elf_digest: &[u8; 32]) -> Result<Admitted, Refused> {
    let report = check(receipt, Mode::Receipt);
    for s in &report.steps {
        if let Status::Fail { field, why } = &s.status {
            return Err(Refused::Step { link: s.link, field, why: why.clone() });
        }
    }
    let (bundle, chain) = Bundle::decode(receipt).map_err(|e| Refused::Step {
        link: Link::Tests,
        field: "format",
        why: Why::Format(e),
    })?;
    if bundle.receipt.build.elf_digest != *elf_digest {
        return Err(Refused::OtherElf);
    }
    let r = &bundle.receipt;
    let (kind, extra_axioms) = (r.admission.kind(), r.proofs.extra_axioms);
    let mut trailer_digest = [0u8; 32];
    trailer_digest.copy_from_slice(r.admission.trailer_digest());
    let publisher = crate::steps::publisher(r);
    Ok(Admitted { receipt_id: chain.id(), kind, extra_axioms, trailer_digest, publisher })
}
