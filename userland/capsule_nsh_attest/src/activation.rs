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

//! The credential step on the machine: the pair `credential.rs` looks at,
//! read from the store, activated by the kernel under `Enrol` with the EK
//! this TPM holds, and the answer kept beside it.

use alloc::vec::Vec;

use crate::credential::{Credential, Step, ANSWER_PATH, BLOB_PATH, FILE_MAX, SECRET_PATH};
use crate::store::{self, Found};
use crate::tpm_keys::ek_kind;
use nonos_libc::enroll::{activate, SECRET_MAX};
use nonos_libc::slice::bytes::debug_line;

const ENODEV: i64 = -19;
const EIO: i64 = -5;

pub fn tend(c: &mut Credential) {
    let files = match (store::read(BLOB_PATH, FILE_MAX), store::read(SECRET_PATH, FILE_MAX)) {
        (Found::Bytes(blob), Found::Bytes(secret)) => Some((blob, secret)),
        _ => None,
    };
    if let Some(l) = line(c.step(files, answer, |a| store::put(ANSWER_PATH, a))) {
        let _ = debug_line(&l);
    }
}

fn answer(blob: &[u8], secret: &[u8]) -> Result<Vec<u8>, i64> {
    let kind = ek_kind().ok_or(ENODEV)?;
    let mut out = [0u8; SECRET_MAX];
    let n = activate(kind, blob, secret, &mut out);
    let got = usize::try_from(n).ok().filter(|n| *n > 0).and_then(|n| out.get(..n));
    let answer = got.map(<[u8]>::to_vec).ok_or(if n < 0 { n } else { EIO });
    out.fill(0);
    answer
}

/// The serial line for `step`, none while waiting.
pub fn line(step: Step) -> Option<Vec<u8>> {
    let text: &[u8] = match step {
        Step::Waiting => return None,
        Step::Answered => {
            b"credential activated against this TPM; answer written to /nonos/nsh/credential.answer"
        }
        Step::Unkept => b"credential activated, but the store did not keep the answer; tried again",
        Step::Refused(_) => b"credential not activated: made for another EK or AK, or cut; errno ",
    };
    let mut out = Vec::from(&b"[NSH-ATTEST] "[..]);
    out.extend_from_slice(text);
    if let Step::Refused(rc) = step {
        out.extend_from_slice(alloc::format!("{}", rc.unsigned_abs()).as_bytes());
    }
    out.push(b'\n');
    Some(out)
}
