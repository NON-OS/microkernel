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

//! The receipt: the report, and the NONOSATT document the TPM signed with
//! the challenge of the report as its qualifying data.

use alloc::vec;
use alloc::vec::Vec;

use hwreport_seal::{challenge, write, Sealed};
use nonos_libc::mk_attest_doc;

use crate::failed::Failed;

/// The largest document the kernel writes (capsule_about doc_parse/layout.rs).
const DOC_CAP: usize = 1024 * 1024 + 64 * 1024;
/// The fixed bytes of the bundle: magic, version, reserved and two lengths.
const FRAME: usize = 16 + 2 + 2 + 4 + 4;

pub fn receipt(report: &[u8]) -> Result<Vec<u8>, Failed> {
    let mut doc = vec![0u8; DOC_CAP];
    let rc = mk_attest_doc(&challenge(report), &mut doc);
    let n = usize::try_from(rc).map_err(|_| Failed::Quote(rc))?;
    if n > doc.len() {
        return Err(Failed::QuoteLength(n));
    }
    doc.truncate(n);
    let mut out = vec![0u8; FRAME + report.len() + n];
    let len = write(&Sealed { report, quote: &doc }, &mut out).map_err(Failed::Bundle)?;
    out.truncate(len);
    Ok(out)
}
