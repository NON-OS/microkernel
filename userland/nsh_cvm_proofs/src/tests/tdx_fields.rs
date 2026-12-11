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

//! The TD report refusals a genuine quote signature cannot reach on the
//! recorded quotes (an untrusted TDX module, a debuggable TD), shown on
//! `judge`, which `check` calls once the signature has verified.

use crate::tdx_vectors::*;
use nsh_cvm::tdx::fields::{at_least, judge};
use nsh_cvm::tdx::{pck, quote, sigdata, TdxRefusal as R};

fn judged(change: impl FnOnce(&mut [u8])) -> Option<R> {
    let q = quote::parse(V4).unwrap();
    let pck = pck::check(sigdata::parse(q.sig_data).unwrap().pem, &INTEL_CRLS, TDX_NOW).unwrap();
    let mut body = q.body.to_vec();
    change(&mut body);
    let r = [release(V4)];
    judge(4, &body, &pck, &report_data(V4), &policy(&r, V4)).err()
}

#[test]
fn seam_and_debug() {
    assert_eq!(judged(|_| ()), None);
    assert_eq!(judged(|b| b[64] = 1), Some(R::Seam));
    assert_eq!(judged(|b| b[112] = 1), Some(R::Seam));
    assert_eq!(judged(|b| b[120] |= 1), Some(R::Debug));
    assert_eq!(judged(|b| b[136] ^= 1), Some(R::Measurement));
    assert_eq!(judged(|b| b[424] ^= 1), Some(R::Measurement));
    // RTMR 3 belongs to the running system and is not compared.
    assert_eq!(judged(|b| b[472] ^= 1), None);
}

#[test]
fn tcb_comparison_is_by_component() {
    assert!(at_least(&[2, 1, 3], &[2, 1, 3]));
    assert!(!at_least(&[2, 1, 3], &[1, 2, 3]));
    assert!(!at_least(&[2, 1], &[2, 1, 0]));
}

#[test]
fn pem_reads_the_strict_form_alone() {
    use nsh_cvm::tdx::pem::certificates;
    let one = b"-----BEGIN CERTIFICATE-----\nAAEC\n-----END CERTIFICATE-----\n";
    assert_eq!(certificates(one).unwrap(), vec![vec![0, 1, 2]]);
    let padded = b"-----BEGIN CERTIFICATE-----\nAAE=\n-----END CERTIFICATE-----\n";
    assert_eq!(certificates(padded).unwrap(), vec![vec![0, 1]]);
    for bad in [
        &b"-----BEGIN CERTIFICATE-----\nAA*C\n-----END CERTIFICATE-----\n"[..],
        b"-----BEGIN CERTIFICATE-----\nAAE\n-----END CERTIFICATE-----\n",
        b"-----BEGIN CERTIFICATE-----\nA===\n-----END CERTIFICATE-----\n",
        b"-----BEGIN CERTIFICATE-----\nAA==AAEC\n-----END CERTIFICATE-----\n",
        b"junk-----BEGIN CERTIFICATE-----\nAAEC\n-----END CERTIFICATE-----\n",
        b"-----BEGIN CERTIFICATE-----\nAAEC\n",
    ] {
        assert!(certificates(bad).is_none(), "{}", String::from_utf8_lossy(bad));
    }
    assert!(certificates(&one.repeat(5)).is_none(), "more than four");
}
