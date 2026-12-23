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

//! Opening Intel collateral as Intel serves it, TCB Info here and the QE
//! Identity in `qe`: `{"tcbInfo":{...},"signature":"..."}`
//! with the signing chain beside it. The signature, ECDSA P-256 over
//! SHA-256 of the exact bytes of the `tcbInfo` value, must verify under the
//! Intel SGX TCB Signing certificate, which the pinned Intel SGX Root CA
//! signed; the document must be for TDX, cover the time of the check, and
//! carry at least the evaluation number the policy asks for.

use super::doc::{read, TcbInfo};
use super::field::hex_bytes;
use crate::json::{parse, Node};
use crate::tdx::pck::ROOT;
use crate::tdx::pem;
use crate::x509::{parse as cert, revoked_under, verify_p256, Cert, Key};
use sha2::{Digest, Sha256};

const SIGNER: &[u8] = b"Intel SGX TCB Signing";

/// Whether `chain` is the TCB Signing certificate, signed by the pinned
/// root, and the root itself when given; its key when it is.
fn signer_key(chain: &[u8], crls: &[&[u8]], now: u64) -> Option<[u8; 65]> {
    let certs = pem::certificates(chain)?;
    let (signer, rest) = certs.split_first()?;
    if !rest.iter().all(|c| c.as_slice() == ROOT) || rest.len() > 1 {
        return None;
    }
    let (signer, root) = (cert(signer)?, cert(ROOT)?);
    let named = signer.subject.windows(SIGNER.len()).any(|w| w == SIGNER);
    let Key::P256(key) = signer.key else { return None };
    let admitted = admitted(&signer, &root, crls, now);
    (named && signer.signed_by(&root) && admitted).then_some(*key)
}

/// Whether `signer` covers `now` and a current list of `root` in `crls`
/// exists and does not name it.
pub fn admitted(signer: &Cert<'_>, root: &Cert<'_>, crls: &[&[u8]], now: u64) -> bool {
    signer.valid_at(now) && revoked_under(crls, now, root, &[signer.serial]) == Some(false)
}

/// `read` of the `member` value of `doc`, when the `signature` beside it
/// verifies over the exact bytes of that value under `chain`, whose signing
/// certificate covers `now` and is named by no current root list in `crls`;
/// with no current root list, nothing is read.
pub fn signed<T>(
    doc: &[u8],
    chain: &[u8],
    crls: &[&[u8]],
    now: u64,
    member: &[u8],
    read: impl FnOnce(&Node<'_>) -> Option<T>,
) -> Option<T> {
    let top = parse(doc)?;
    let (body, sig) = (top.get(member)?, top.get(b"signature")?.str()?);
    let sig: [u8; 64] = hex_bytes(sig)?;
    let (r, s) = sig.split_at(32);
    let digest = Sha256::digest(body.raw);
    let key = signer_key(chain, crls, now)?;
    verify_p256(&key, &digest, r.try_into().ok()?, s.try_into().ok()?).then_some(())?;
    read(body)
}

/// Whether a document issued at `issued`, next updated at `next` and at
/// evaluation `evaluation` is current at `now` and at `min` or later.
pub fn current(issued: u64, next: u64, evaluation: u32, now: u64, min: u32) -> bool {
    issued <= now && now < next && evaluation >= min
}

/// The TCB Info in `doc`, signed under `chain`, current at `now` and at
/// evaluation `min_evaluation` or later; None otherwise.
pub fn open(
    doc: &[u8],
    chain: &[u8],
    crls: &[&[u8]],
    now: u64,
    min_evaluation: u32,
) -> Option<TcbInfo> {
    let info = signed(doc, chain, crls, now, b"tcbInfo", read)?;
    current(info.issued, info.next_update, info.evaluation, now, min_evaluation).then_some(info)
}
