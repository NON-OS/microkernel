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

//! Both readable recorded quotes pass, and the verdict says what they are.

use crate::tdx_vectors::*;
use nsh_cvm::tdx::{check, pck, pem, quote, sigdata};

#[test]
fn the_version_4_quote_passes() {
    let r = [release(V4)];
    let v = check(V4, &report_data(V4), &policy(&r, V4)).expect("passes");
    assert_eq!((v.version, v.release), (4, 0));
    assert_eq!(&v.tee_tcb_svn[..3], &[6, 1, 3]);
}

#[test]
fn the_version_5_quote_passes_among_other_releases() {
    let r = [release(V4), release(V5)];
    let v = check(V5, &report_data(V5), &policy(&r, V5)).expect("passes");
    assert_eq!((v.version, v.release), (5, 1));
}

#[test]
fn each_pck_chain_names_a_platform_and_its_tcb() {
    for q in [V4, V5] {
        let sd = sigdata::parse(quote::parse(q).unwrap().sig_data).expect("signature data");
        assert_eq!(pem::certificates(sd.pem).unwrap().len(), 3);
        let p = pck::check(sd.pem, &INTEL_CRLS, TDX_NOW).expect("chain");
        assert_ne!(p.fmspc, [0; 6]);
        assert!(p.tcb.pce_svn > 0);
    }
}

#[test]
fn report_data_is_the_labelled_digest_of_the_challenge() {
    use nsh_cvm::tdx::bind::report_data;
    let zero = report_data(&[0u8; 32]);
    assert_ne!(zero, nsh_cvm::snp::bind::report_data(&[0u8; 32]));
    assert_eq!(&zero[..8], &EXPECTED_ZERO_PREFIX);
}

// SHA-512("nsh/1 tdx report\0" || 32 zero bytes), computed independently.
const EXPECTED_ZERO_PREFIX: [u8; 8] = [0xe9, 0xd7, 0x0b, 0x30, 0x30, 0xde, 0x59, 0x68];
