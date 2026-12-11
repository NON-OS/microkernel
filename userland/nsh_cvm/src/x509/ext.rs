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

//! The extensions the check reads (RFC 5280, 4.2). The AMD VCEK and VLEK
//! carry the TCB they were derived for and the chip id under
//! 1.3.6.1.4.1.3704.1 (AMD, "Versioned Chip Endorsement Key (VCEK)
//! Certificate and KDS Interface Specification", 57230, 2.3). Intel PCK
//! carries its SGX extension under 1.2.840.113741.1.13.1. Every other
//! extension is passed over unless it is critical.

use crate::der::{unsigned, Der, BOOLEAN, INTEGER, OCTET_STRING, OID, SEQUENCE};

/// 1.3.6.1.4.1.3704.1, the AMD arc for the VCEK extensions.
const AMD: [u8; 8] = [0x2b, 0x06, 0x01, 0x04, 0x01, 0x9c, 0x78, 0x01];
/// 1.2.840.113741.1.13.1, Intel SGX extension.
const INTEL_SGX: [u8; 9] = [0x2a, 0x86, 0x48, 0x86, 0xf8, 0x4d, 0x01, 0x0d, 0x01];
/// keyUsage, basicConstraints and subjectAltName, the critical extensions
/// a vendor sets; a TPM EK certificate has an empty subject and names the
/// TPM in a critical subjectAltName (TCG EK Credential Profile, 3.2).
const KNOWN_CRITICAL: [[u8; 3]; 3] = [[0x55, 0x1d, 0x0f], [0x55, 0x1d, 0x13], [0x55, 0x1d, 0x11]];

/// The security patch levels AMD names, by the last arc of 3704.1.3.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Spl {
    pub boot_loader: Option<u8>,
    pub tee: Option<u8>,
    pub snp: Option<u8>,
    pub microcode: Option<u8>,
    pub fmc: Option<u8>,
}

#[derive(Clone, Copy, Default)]
pub struct Extensions<'a> {
    pub spl: Spl,
    /// 3704.1.4: the chip id, 64 bytes on Milan and Genoa, 8 on Turin.
    pub hwid: Option<&'a [u8]>,
    /// 3704.1.2: the product name, an IA5String such as `Milan-B0`.
    pub product: Option<&'a [u8]>,
    /// Intel SGX extension, its SEQUENCE body.
    pub intel_sgx: Option<&'a [u8]>,
}

/// The extensions in the content of an Extensions SEQUENCE. None for one named
/// twice, a critical one the check does not know, or one that does not read.
pub fn read(body: &[u8]) -> Option<Extensions<'_>> {
    let (mut all, mut e) = (Der::new(body), Extensions::default());
    let mut seen: [&[u8]; 32] = [&[]; 32];
    let mut n = 0;
    while !all.is_empty() {
        let mut one = all.inner(SEQUENCE)?;
        let oid = one.body(OID)?;
        let critical = match one.optional(BOOLEAN) {
            Some(b) if b.body == [0xff] => true,
            Some(_) => return None,
            None => false,
        };
        let value = one.body(OCTET_STRING)?;
        if !one.is_empty() || n == seen.len() || seen[..n].contains(&oid) {
            return None;
        }
        seen[n] = oid;
        n += 1;
        if !take(&mut e, oid, value)? && critical && !KNOWN_CRITICAL.iter().any(|k| k == oid) {
            return None;
        }
    }
    Some(e)
}

/// Records one extension. Some(true) when it is one the check reads.
fn take<'a>(e: &mut Extensions<'a>, oid: &[u8], value: &'a [u8]) -> Option<bool> {
    if oid == INTEL_SGX {
        e.intel_sgx = Some(Der::new(value).body(SEQUENCE)?);
        return Some(true);
    }
    let Some(rest) = oid.strip_prefix(&AMD[..]) else { return Some(false) };
    match rest {
        [0x02] => e.product = Some(Der::new(value).body(0x16)?),
        [0x04] => e.hwid = Some(value),
        [0x03, arc] => {
            let slot = match arc {
                1 => &mut e.spl.boot_loader,
                2 => &mut e.spl.tee,
                3 => &mut e.spl.snp,
                8 => &mut e.spl.microcode,
                9 => &mut e.spl.fmc,
                _ => return Some(false),
            };
            *slot = Some(spl(value)?);
        }
        _ => return Some(false),
    }
    Some(true)
}

/// A patch level: a DER INTEGER 0 to 255 filling the OCTET STRING.
fn spl(value: &[u8]) -> Option<u8> {
    let mut d = Der::new(value);
    let int = unsigned(d.body(INTEGER)?)?;
    match (d.is_empty(), int) {
        (true, [b]) => Some(*b),
        _ => None,
    }
}
