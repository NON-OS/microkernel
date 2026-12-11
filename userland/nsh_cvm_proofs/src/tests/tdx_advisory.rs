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

//! The Intel advisories a verdict names, from the recorded TCB Info, and a
//! policy refusing a platform open to one of them.

use crate::tdx_vectors::*;
use nsh_cvm::tdx::advisory::{number, Advisories, ADVISORIES_MAX};
use nsh_cvm::tdx::{check, TcbGrade, TdxRefusal as R};

#[test]
fn the_version_4_platform_names_its_open_advisories() {
    let r = [release(V4)];
    let v = check(V4, &report_data(V4), &policy(&r, V4)).unwrap();
    assert_eq!(v.tcb, TcbGrade::OutOfDate);
    // The second platform level and the TDX_01 level for ISVSVN 6.
    assert_eq!(v.advisories.ids(), &[1192, 1245, 1312, 1313]);
}

#[test]
fn a_refused_advisory_refuses_the_quote() {
    let r = [release(V4)];
    let mut p = policy(&r, V4);
    p.refused_advisories = &[1313];
    assert_eq!(check(V4, &report_data(V4), &p).err(), Some(R::TcbAdvisory));
    p.refused_advisories = &[837, 1036];
    assert!(check(V4, &report_data(V4), &p).is_ok(), "advisories of older levels only");
}

#[test]
fn advisory_ids_read_strictly() {
    assert_eq!(number(b"INTEL-SA-00837"), Some(837));
    assert_eq!(number(b"INTEL-SA-99999999"), Some(99_999_999));
    for bad in
        [&b"INTEL-SA-"[..], b"INTEL-SA-123456789", b"INTEL-SA-12a", b"AMD-SB-1234", b"intel-sa-1"]
    {
        assert_eq!(number(bad), None);
    }
}

#[test]
fn the_set_is_sorted_without_repeats_and_bounded() {
    let mut a = Advisories::default();
    assert!(a.extend(&[1312, 106, 1312, 837]));
    assert_eq!(a.ids(), &[106, 837, 1312]);
    let mut full = Advisories::default();
    let ids: Vec<u32> = (0..ADVISORIES_MAX as u32).collect();
    assert!(full.extend(&ids));
    assert!(full.insert(5), "already held");
    assert!(!full.insert(ADVISORIES_MAX as u32), "full");
    assert_eq!(full.ids().len(), ADVISORIES_MAX);
}
