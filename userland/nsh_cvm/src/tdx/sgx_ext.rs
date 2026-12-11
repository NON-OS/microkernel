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

//! The SGX extension of a PCK certificate (Intel PCK Certificate and CRL
//! Profile): the platform TCB and the FMSPC, each read once and bounded.

use crate::der::{unsigned, Der, INTEGER, OCTET_STRING, OID, SEQUENCE};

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

/// The TCB and FMSPC from the body of the SGX extension.
pub fn sgx_extension(body: &[u8]) -> Option<(SgxTcb, [u8; 6])> {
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
