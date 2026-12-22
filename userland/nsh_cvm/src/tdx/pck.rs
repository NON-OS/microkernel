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

//! The PCK chain: the PCK certificate, signed by the Intel SGX PCK Platform
//! or Processor CA, signed by the Intel SGX Root CA pinned here as DER from
//! certificates.trustedservices.intel.com. The chain may carry the root as
//! its third certificate; it must then be exactly the pinned one.

use super::pem;
use super::policy::TdxRefusal as R;
use super::revoke;
use super::sgx_ext::sgx_extension;
pub use super::sgx_ext::SgxTcb;
use crate::x509::{parse, Cert, Key};

/// The Intel SGX Root CA.
pub const ROOT: &[u8] = include_bytes!("../../roots/tdx/intel-sgx-root.der");
const INTERMEDIATES: [&[u8]; 2] = [b"Intel SGX PCK Platform CA", b"Intel SGX PCK Processor CA"];
const LEAF: &[u8] = b"Intel SGX PCK Certificate";

/// What a checked PCK chain gives: the PCK public key, 0x04 then x then
/// y, the TCB and the FMSPC.
pub struct Pck {
    pub key: [u8; 65],
    pub tcb: SgxTcb,
    pub fmspc: [u8; 6],
}

/// Whether the PCK CA and the PCK certificate both cover `now`.
pub fn current(mid: &Cert<'_>, leaf: &Cert<'_>, now: u64) -> bool {
    mid.valid_at(now) && leaf.valid_at(now)
}

/// The PCK in the chain `pem`, when every link verifies to the pinned root
/// and the revocation lists in `crls` admit it at `now`.
pub fn check(pem: &[u8], crls: &[&[u8]], now: u64) -> Result<Pck, R> {
    let certs = pem::certificates(pem).ok_or(R::PckChain)?;
    let (leaf, mid) = match certs.as_slice() {
        [l, m] => (l, m),
        [l, m, r] if r.as_slice() == ROOT => (l, m),
        _ => return Err(R::PckChain),
    };
    let both = parse(mid).zip(parse(leaf));
    let (root, (mid, leaf)) = parse(ROOT).zip(both).ok_or(R::PckChain)?;
    let names = |c: &[u8], n: &[u8]| c.windows(n.len()).any(|w| w == n);
    let named = INTERMEDIATES.iter().any(|n| names(mid.subject, n)) && names(leaf.subject, LEAF);
    if !named || !current(&mid, &leaf, now) || !mid.signed_by(&root) || !leaf.signed_by(&mid) {
        return Err(R::PckChain);
    }
    let Key::P256(key) = leaf.key else { return Err(R::PckChain) };
    let sgx = leaf.ext.intel_sgx.and_then(sgx_extension);
    let (tcb, fmspc) = sgx.ok_or(R::PckChain)?;
    revoke::judge(crls, now, &root, &mid, &leaf)?;
    Ok(Pck { key: *key, tcb, fmspc })
}
