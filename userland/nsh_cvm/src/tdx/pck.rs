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
use crate::der::{unsigned, Der, INTEGER, OCTET_STRING, OID, SEQUENCE};
use crate::x509::{parse, Key};

/// The Intel SGX Root CA.
pub const ROOT: &[u8] = include_bytes!("../../roots/tdx/intel-sgx-root.der");
const INTERMEDIATES: [&[u8]; 2] = [b"Intel SGX PCK Platform CA", b"Intel SGX PCK Processor CA"];
const LEAF: &[u8] = b"Intel SGX PCK Certificate";
/// 1.2.840.113741.1.13.1.2 (TCB) and .4 (FMSPC), within the SGX extension.
const TCB_ARC: u8 = 2;
const FMSPC_ARC: u8 = 4;
const SGX: [u8; 9] = [0x2a, 0x86, 0x48, 0x86, 0xf8, 0x4d, 0x01, 0x0d, 0x01];
const SGX_TCB: [u8; 10] = [0x2a, 0x86, 0x48, 0x86, 0xf8, 0x4d, 0x01, 0x0d, 0x01, TCB_ARC];

/// The platform TCB the PCK was issued for: SGX TCB components 1 to 16
/// and the PCE SVN.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SgxTcb {
    pub components: [u8; 16],
    pub pce_svn: u16,
}

/// What a checked PCK chain gives: the PCK public key, 0x04 then x then
/// y, the TCB and the FMSPC.
pub struct Pck {
    pub key: [u8; 65],
    pub tcb: SgxTcb,
    pub fmspc: [u8; 6],
}

/// The PCK in the chain `pem`, when every link verifies to the pinned root.
pub fn check(pem: &[u8]) -> Option<Pck> {
    let certs = pem::certificates(pem)?;
    let (leaf, mid) = match certs.as_slice() {
        [l, m] => (l, m),
        [l, m, r] if r.as_slice() == ROOT => (l, m),
        _ => return None,
    };
    let (root, mid, leaf) = (parse(ROOT)?, parse(mid)?, parse(leaf)?);
    let names = |c: &[u8], n: &[u8]| c.windows(n.len()).any(|w| w == n);
    let named = INTERMEDIATES.iter().any(|n| names(mid.subject, n)) && names(leaf.subject, LEAF);
    if !named || !mid.signed_by(&root) || !leaf.signed_by(&mid) {
        return None;
    }
    let Key::P256(key) = leaf.key else { return None };
    let (tcb, fmspc) = sgx_extension(leaf.ext.intel_sgx?)?;
    Some(Pck { key: *key, tcb, fmspc })
}

/// The TCB and FMSPC from the body of the SGX extension.
fn sgx_extension(body: &[u8]) -> Option<(SgxTcb, [u8; 6])> {
    let (mut all, mut tcb, mut fmspc) = (Der::new(body), None, None);
    while !all.is_empty() {
        let mut one = all.inner(SEQUENCE)?;
        let arc = arc_of(one.body(OID)?, &SGX)?;
        if arc == TCB_ARC {
            tcb = Some(tcb_of(one.body(SEQUENCE)?)?);
        } else if arc == FMSPC_ARC {
            fmspc = Some(one.body(OCTET_STRING)?.try_into().ok()?);
        }
    }
    Some((tcb?, fmspc?))
}

/// The last arc of `oid` under `parent`, when it is one byte.
fn arc_of(oid: &[u8], parent: &[u8]) -> Option<u8> {
    match oid.strip_prefix(parent)? {
        [a] if *a < 0x80 => Some(*a),
        _ => None,
    }
}

/// Components 1 to 16 and the PCE SVN (17), each once; CPUSVN (18) is
/// the components again, passed over.
fn tcb_of(body: &[u8]) -> Option<SgxTcb> {
    let (mut d, mut t, mut seen) = (Der::new(body), SgxTcb::default(), 0u32);
    while !d.is_empty() {
        let mut one = d.inner(SEQUENCE)?;
        let arc = arc_of(one.body(OID)?, &SGX_TCB)?;
        if arc > 18 || seen & (1 << arc) != 0 {
            return None;
        }
        seen |= 1 << arc;
        match arc {
            1..=16 => {
                t.components[arc as usize - 1] = u8::try_from(small(one.body(INTEGER)?)?).ok()?
            }
            17 => t.pce_svn = small(one.body(INTEGER)?)?,
            _ => {}
        }
    }
    (seen & 0x3_fffe == 0x3_fffe).then_some(t)
}

/// A non-negative INTEGER that fits the field: one byte for a component.
fn small(int: &[u8]) -> Option<u16> {
    match unsigned(int)? {
        [b] => Some(u16::from(*b)),
        [h, l] if *h != 0 => Some(u16::from_be_bytes([*h, *l])),
        _ => None,
    }
}
