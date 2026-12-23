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

//! Revocation of a PCK chain on the Intel lists: each recorded quote gets
//! past revocation with the root and Platform CA lists at a time they
//! cover; a missing
//! list, a list out of its time or an altered list refuses it; and the
//! first PCK certificate serial the Platform CA list names is refused. The
//! TCB Info and QE Identity open only under a current root list, which must
//! not name their signing certificate.

use crate::tdx_vectors::*;
use nsh_cvm::tdx::tcb::{open, open_qe};
use nsh_cvm::tdx::{check, pem, quote, revocation, sigdata, TdxRefusal as R};
use nsh_cvm::x509::parse;

fn run(q: &[u8], crls: &[&[u8]], now: u64) -> Result<(), R> {
    let r = [release(q)];
    let mut p = policy(&r, q);
    (p.crls, p.now) = (crls, now);
    check(q, &report_data(q), &p).map(|_| ())
}

#[test]
fn every_accepted_quote_passes_inside_the_lists() {
    // The version 5 platform stops at the TCB level, after revocation.
    for (q, end) in [(V4, Ok(())), (V5, Err(R::TcbStatus))] {
        assert_eq!(run(q, &INTEL_CRLS, TDX_NOW), end);
        assert_eq!(run(q, &[ROOT_CRL, PLATFORM_CRL], PLATFORM_NEXT - 1), end);
    }
}

#[test]
fn a_missing_late_or_altered_list_refuses() {
    assert_eq!(run(V4, &[], TDX_NOW), Err(R::Revocation));
    assert_eq!(run(V4, &[ROOT_CRL], TDX_NOW), Err(R::Revocation), "no Platform CA list");
    assert_eq!(run(V4, &[PLATFORM_CRL], TDX_NOW), Err(R::Revocation), "no root list");
    let wrong = [ROOT_CRL, PROCESSOR_CRL];
    assert_eq!(run(V4, &wrong, TDX_NOW), Err(R::Revocation), "the other CA list");
    assert_eq!(run(V4, &INTEL_CRLS, PLATFORM_NEXT), Err(R::Revocation));
    assert_eq!(run(V4, &INTEL_CRLS, 1_796_855_222), Err(R::Revocation), "before thisUpdate");
    let mut bent = PLATFORM_CRL.to_vec();
    let at = bent.len() - 5;
    bent[at] ^= 1;
    assert_eq!(run(V4, &[ROOT_CRL, &bent], TDX_NOW), Err(R::Revocation));
}

/// The first serial the Platform CA list revokes, 20 bytes.
const REVOKED: [u8; 20] = [
    0x6f, 0xc3, 0x4e, 0x50, 0x23, 0xe7, 0x28, 0x92, 0x34, 0x35, 0xd6, 0x1a, 0xa4, 0xb8, 0x3c, 0x61,
    0x81, 0x66, 0xad, 0x35,
];

#[test]
fn a_pck_certificate_the_platform_list_names_is_revoked() {
    let q = quote::parse(V4).unwrap();
    let certs = pem::certificates(sigdata::parse(q.sig_data).unwrap().pem).unwrap();
    let (leaf, mid) = (certs[0].clone(), &certs[1]);
    let at = leaf.windows(2).position(|w| w == [0x02, 0x14]).expect("a 20-byte serial") + 2;
    let mut named = leaf.clone();
    named[at..at + 20].copy_from_slice(&REVOKED);
    let root = parse(nsh_cvm::tdx::pck::ROOT).unwrap();
    let (mid, leaf, named) = (parse(mid).unwrap(), parse(&leaf).unwrap(), parse(&named).unwrap());
    assert_eq!(named.serial, REVOKED);
    assert_eq!(revocation(&INTEL_CRLS, TDX_NOW, &root, &mid, &leaf), Ok(()));
    assert_eq!(revocation(&INTEL_CRLS, TDX_NOW, &root, &mid, &named), Err(R::Revoked));
    assert_eq!(revocation(&INTEL_CRLS, TDX_NOW, &root, &leaf, &mid), Err(R::Revocation));
}

#[test]
fn tcb_collateral_opens_only_under_a_current_root_list() {
    let fmspc = |crls: &[&[u8]]| open(TCB_V4, TCB_CHAIN, crls, TDX_NOW, 0).map(|i| i.fmspc);
    assert_eq!(fmspc(&INTEL_CRLS), Some([0xb0, 0xc0, 0x6f, 0, 0, 0]));
    let v5 = open(TCB_V5, TCB_CHAIN, &INTEL_CRLS, TDX_NOW, 0).map(|i| i.fmspc);
    assert_eq!(v5, Some([0x90, 0xc0, 0x6f, 0, 0, 0]));
    assert_eq!(fmspc(&[]), None);
    assert_eq!(fmspc(&[PLATFORM_CRL, PROCESSOR_CRL]), None);
    assert!(open_qe(QE_IDENTITY, TCB_CHAIN, &[ROOT_CRL], TDX_NOW, 0).is_some());
    assert!(open_qe(QE_IDENTITY, TCB_CHAIN, &[PLATFORM_CRL], TDX_NOW, 0).is_none());
}
