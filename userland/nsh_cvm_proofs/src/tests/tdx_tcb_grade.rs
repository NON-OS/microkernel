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

//! The TCB level rule on the recorded TCB Info, one value at a time around
//! the edges of its levels: the platform SGX components, the PCE SVN, the
//! TDX components, the module identity and its ISVSVN, and the SEAM
//! signer and attributes.

use crate::tdx_vectors::*;
use nsh_cvm::tdx::pck::SgxTcb;
use nsh_cvm::tdx::tcb::{grade, open, TcbInfo};
use nsh_cvm::tdx::TcbGrade::{self, OutOfDate as Old, Unaccepted as No, UpToDate as Up};

const SEAM: ([u8; 48], [u8; 8]) = ([0; 48], [0; 8]);

fn info() -> TcbInfo {
    open(TCB_V5, TCB_CHAIN, &INTEL_CRLS, TDX_NOW, 0).unwrap()
}

fn svn(head: &[u8]) -> [u8; 16] {
    let mut out = [0; 16];
    out[..head.len()].copy_from_slice(head);
    out
}

fn graded(sgx: &[u8], pce: u16, tee: &[u8]) -> TcbGrade {
    let pck = SgxTcb { components: svn(sgx), pce_svn: pce };
    grade(&info(), &pck, &svn(tee), &SEAM).0
}

const SGX: [u8; 8] = [4, 4, 2, 2, 4, 1, 0, 5];

#[test]
fn the_newest_platform_and_module_are_up_to_date() {
    assert_eq!(graded(&SGX, 13, &[11, 1, 4]), Up);
    assert_eq!(graded(&[9; 16], u16::MAX, &[255, 1, 255]), Up);
}

#[test]
fn one_step_below_a_level_drops_to_the_next() {
    assert_eq!(graded(&[3, 4, 2, 2, 4, 1, 0, 5], 13, &[11, 1, 4]), Old);
    assert_eq!(graded(&SGX, 13, &[11, 1, 3]), Old);
    assert_eq!(graded(&SGX, 13, &[10, 1, 4]), Old);
    assert_eq!(graded(&SGX, 12, &[11, 1, 4]), Old);
    // Below every platform level: no grade at all.
    assert_eq!(graded(&SGX, 4, &[11, 1, 4]), No);
    assert_eq!(graded(&[1, 2, 2, 2, 3, 1, 0, 5], 13, &[11, 1, 4]), No);
    // Below every level of the TDX_01 identity.
    assert_eq!(graded(&SGX, 13, &[1, 1, 4]), No);
}

#[test]
fn the_module_major_version_selects_the_identity_and_the_tdx_skip() {
    // TDX_03 sets its own ISVSVN levels: 5 up to date, 3 out of date.
    assert_eq!(graded(&SGX, 13, &[5, 3, 4]), Up);
    assert_eq!(graded(&SGX, 13, &[4, 3, 4]), Old);
    // No TDX_02 identity in the file.
    assert_eq!(graded(&SGX, 13, &[11, 2, 4]), No);
    // Major version 0 compares every TDX component, the first included.
    assert_eq!(graded(&SGX, 13, &[5, 0, 4]), Up);
    assert_eq!(graded(&SGX, 13, &[4, 0, 4]), No);
}

#[test]
fn the_seam_signer_and_attributes_must_match_the_identity() {
    let pck = SgxTcb { components: svn(&SGX), pce_svn: 13 };
    let mut seam = SEAM;
    seam.0[0] = 1;
    assert_eq!(grade(&info(), &pck, &svn(&[11, 1, 4]), &seam).0, No);
    let mut seam = SEAM;
    seam.1[7] = 0x80;
    assert_eq!(grade(&info(), &pck, &svn(&[11, 1, 4]), &seam).0, No);
}
