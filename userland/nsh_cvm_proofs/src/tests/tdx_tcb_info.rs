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

//! Intel TCB Info as the check opens it: the recorded files under the
//! recorded chain, and every change to the document, the chain, the time
//! or the policy that must refuse it.

use crate::tdx_vectors::*;
use nsh_cvm::tdx::tcb::open;
use nsh_cvm::tdx::{check, TcbGrade, TdxRefusal as R};

const EVALUATION: u32 = 20;
/// The issueDate and nextUpdate of each file: 2026-12-10 07:52:57 and
/// 08:35:24 UTC, and 30 days on.
const WINDOWS: [(&[u8], u64, u64); 2] =
    [(TCB_V4, 1_796_889_177, 1_799_481_177), (TCB_V5, 1_796_891_724, 1_799_483_724)];

fn opens(doc: &[u8], chain: &[u8], now: u64, min: u32) -> bool {
    open(doc, chain, now, min).is_some()
}

#[test]
fn the_recorded_files_open_inside_their_window() {
    for (doc, issued, next) in WINDOWS {
        let info = open(doc, TCB_CHAIN, TDX_NOW, EVALUATION).unwrap();
        assert_eq!((info.issued, info.next_update, info.evaluation), (issued, next, 20));
        assert_eq!((info.levels.len(), info.identities.len()), (4, 2));
        assert!(opens(doc, TCB_CHAIN, issued, 0));
        assert!(opens(doc, TCB_CHAIN, next - 1, 0));
        assert!(!opens(doc, TCB_CHAIN, issued - 1, 0));
        assert!(!opens(doc, TCB_CHAIN, next, 0));
        assert!(!opens(doc, TCB_CHAIN, TDX_NOW, EVALUATION + 1));
    }
    assert_eq!(open(TCB_V4, TCB_CHAIN, TDX_NOW, 0).unwrap().fmspc, [0xb0, 0xc0, 0x6f, 0, 0, 0]);
    assert_eq!(open(TCB_V5, TCB_CHAIN, TDX_NOW, 0).unwrap().fmspc, [0x90, 0xc0, 0x6f, 0, 0, 0]);
}

#[test]
fn every_byte_of_the_signed_body_and_the_signature_counts() {
    let body = TCB_V4.windows(10).position(|w| w == b"{\"id\":\"TDX").unwrap();
    let end = TCB_V4.len() - 1;
    for at in body..end {
        let mut d = TCB_V4.to_vec();
        d[at] ^= 0x01;
        assert!(!opens(&d, TCB_CHAIN, TDX_NOW, 0), "byte {at} changed and opened");
    }
    let mut extra = TCB_V4.to_vec();
    extra.push(b'x');
    assert!(!opens(&extra, TCB_CHAIN, TDX_NOW, 0));
}

#[test]
fn the_chain_must_be_the_tcb_signer_under_the_pinned_root() {
    let pem = core::str::from_utf8(TCB_CHAIN).unwrap();
    let cut = pem.find("-----END CERTIFICATE-----\n").unwrap() + 26;
    let (signer, root) = pem.split_at(cut);
    assert!(opens(TCB_V4, signer.as_bytes(), TDX_NOW, 0));
    assert!(!opens(TCB_V4, root.as_bytes(), TDX_NOW, 0));
    assert!(!opens(TCB_V4, [root, signer].concat().as_bytes(), TDX_NOW, 0));
    assert!(!opens(TCB_V4, [signer, signer].concat().as_bytes(), TDX_NOW, 0));
    assert!(!opens(TCB_V4, b"", TDX_NOW, 0));
}

#[test]
fn the_check_refuses_collateral_that_does_not_fit() {
    let r = [release(V4)];
    let run = |f: &dyn Fn(&mut nsh_cvm::tdx::TdxPolicy)| {
        let mut p = policy(&r, V4);
        f(&mut p);
        check(V4, &report_data(V4), &p)
    };
    assert_eq!(run(&|_| ()).unwrap().tcb, TcbGrade::OutOfDate);
    assert_eq!(run(&|p| p.tcb_info = TCB_V5).err(), Some(R::TcbInfo));
    assert_eq!(run(&|p| p.tcb_info = b"{}").err(), Some(R::TcbInfo));
    // The QE Identity, read first, carries the same evaluation floor and
    // was issued after both TCB Info files, so it refuses these first; the
    // TCB Info window and floor are shown on `open` above.
    assert_eq!(run(&|p| p.min_tcb_evaluation = 21).err(), Some(R::QeCollateral));
    assert_eq!(run(&|p| p.now = WINDOWS[0].1 - 1).err(), Some(R::QeCollateral));
    assert_eq!(run(&|p| p.worst_tcb = TcbGrade::UpToDate).err(), Some(R::TcbStatus));
}

/// The measurement this unit publishes: under Intel TCB Info at
/// evaluation 20, neither recorded platform is up to date. The version 4
/// platform is `OutOfDate`; the version 5 platform, its PCK SGX component
/// 8 at 3 where every level asks 5, meets no level at all.
#[test]
fn neither_recorded_platform_is_up_to_date() {
    let r = [release(V4)];
    let mut p = policy(&r, V4);
    assert_eq!(check(V4, &report_data(V4), &p).unwrap().tcb, TcbGrade::OutOfDate);
    p.worst_tcb = TcbGrade::UpToDate;
    assert_eq!(check(V4, &report_data(V4), &p).err(), Some(R::TcbStatus));
    let r = [release(V5)];
    let p = policy(&r, V5);
    assert_eq!(check(V5, &report_data(V5), &p).err(), Some(R::TcbStatus));
}
