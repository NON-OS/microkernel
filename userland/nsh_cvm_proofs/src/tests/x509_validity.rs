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

//! A certificate is taken only inside its validity period, at the time the
//! policy names: the SNP endorsement key, and the TDX PCK and its CA.

use crate::snp_vectors::*;
use crate::tdx_vectors::{INTEL_CRLS, TCB_CHAIN, TCB_V4, TDX_NOW, V4};
use nsh_cvm::snp::{check, SnpRefusal};
use nsh_cvm::tdx::tcb::{admitted, signed};
use nsh_cvm::tdx::{pck, pem, quote, sigdata, TdxRefusal};
use nsh_cvm::x509::parse;

fn snp_at(now: u64) -> Option<SnpRefusal> {
    let m = [measurement(MILAN_A), measurement(MILAN_B)];
    let mut p = policy_for(&m, &ALL);
    p.now = now;
    check(MILAN_A, MILAN_A_VCEK, &report_data(MILAN_A), &p).err()
}

#[test]
fn the_vcek_is_refused_outside_its_validity() {
    let vcek = parse(MILAN_A_VCEK).expect("the recorded VCEK parses");
    assert!(vcek.not_before < NOW && NOW < vcek.not_after);
    assert_eq!(snp_at(vcek.not_after + 1), Some(SnpRefusal::Cert));
    assert_eq!(snp_at(vcek.not_before - 1), Some(SnpRefusal::Cert));
    assert_ne!(snp_at(vcek.not_after), Some(SnpRefusal::Cert));
    assert_ne!(snp_at(vcek.not_before), Some(SnpRefusal::Cert));
}

fn v4_pem() -> &'static [u8] {
    let q = quote::parse(V4).ok().expect("the recorded quote parses");
    sigdata::parse(q.sig_data).expect("its certification data parses").pem
}

#[test]
fn the_pck_chain_is_refused_outside_its_validity() {
    let pem_bytes = v4_pem();
    let certs = pem::certificates(pem_bytes).expect("the PCK chain decodes");
    let (leaf, mid) = (parse(&certs[0]).expect("leaf"), parse(&certs[1]).expect("CA"));
    assert!(pck::check(pem_bytes, &INTEL_CRLS, TDX_NOW).is_ok());
    let after = leaf.not_after.min(mid.not_after) + 1;
    let before = leaf.not_before.max(mid.not_before) - 1;
    assert_eq!(pck::check(pem_bytes, &INTEL_CRLS, after).err(), Some(TdxRefusal::PckChain));
    assert_eq!(pck::check(pem_bytes, &INTEL_CRLS, before).err(), Some(TdxRefusal::PckChain));
}

#[test]
fn a_pck_ca_outside_its_validity_fails_the_chain_though_the_leaf_is_current() {
    let certs = pem::certificates(v4_pem()).expect("the PCK chain decodes");
    let leaf = parse(&certs[0]).expect("leaf");
    let (ends, starts) = (parse(MILAN_A_VCEK).expect("a"), parse(MILAN_B_VCEK).expect("b"));
    assert!(leaf.valid_at(ends.not_after + 1) && leaf.valid_at(starts.not_before - 1));
    assert!(pck::current(&ends, &leaf, ends.not_after));
    assert!(!pck::current(&ends, &leaf, ends.not_after + 1));
    assert!(!pck::current(&starts, &leaf, starts.not_before - 1));
}

#[test]
fn the_tcb_signing_certificate_is_read_only_inside_its_validity() {
    let opens = |now| signed(TCB_V4, TCB_CHAIN, &INTEL_CRLS, now, b"tcbInfo", |_| Some(()));
    assert!(opens(TDX_NOW).is_some());
    let (root, starts) = (parse(pck::ROOT).expect("root"), parse(MILAN_B_VCEK).expect("b"));
    assert!(admitted(&starts, &root, &INTEL_CRLS, starts.not_before));
    assert!(!admitted(&starts, &root, &INTEL_CRLS, starts.not_before - 1));
    assert!(!admitted(&starts, &root, &[], starts.not_before));
}
