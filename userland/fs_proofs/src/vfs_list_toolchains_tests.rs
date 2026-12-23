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

//! A listing under /toolchains answers why it holds nothing
//! (capsule_vfs/src/server/handlers/list.rs): the bundles give an empty
//! listing for a path they refuse, so the handler asks the stat first and
//! answers its errno. A name no bundle holds, such as the `*` a shell left
//! unexpanded, is ENOENT; a refused bundle EIO; a list not answered yet
//! EAGAIN; a file ENOTDIR; every other listing is as it was.

use nonos_libc::toolchain::{
    fail_next_list, fail_reads, refuse_toolchain, toolchain_reads, LIST_EIO,
};

use super::super::super::list::list;
use super::super::listed;
use crate::files_fixture::PID;
use crate::protocol::{Request, EAGAIN, EIO, ENOENT, ENOTDIR, HDR_LEN, LIST_CHILDREN, OP_LIST};
use crate::store::{CallerRoot::Unrooted, Store};
use crate::tests::vfs_bundles_tests::fixture::{bytes, go_bundle, store_over};

/// The status of the LIST_CHILDREN form for `dir`.
fn children_status(s: &mut Store, dir: &str) -> i32 {
    let tail = [u8::try_from(dir.len()).expect("a short path")];
    let payload = [&PID.to_le_bytes()[..], &tail, dir.as_bytes(), &[LIST_CHILDREN]].concat();
    let req = Request { op: OP_LIST, flags: 0, request_id: 1, payload: &payload };
    let rx = list(s, req, PID, || Unrooted);
    let status = rx.get(HDR_LEN..HDR_LEN + 4).and_then(|b| b.try_into().ok());
    status.map_or(i32::MIN, i32::from_le_bytes)
}

#[test]
fn a_bundle_lists_as_before() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    let asked = toolchain_reads();
    let top = listed(&mut s, "/toolchains").expect("the top");
    assert_eq!(top, ["/toolchains/go/"]);
    assert_eq!(toolchain_reads(), asked, "the stat of the top mounts nothing");
    assert_eq!(children_status(&mut s, "/toolchains/go"), 0);
    let go = listed(&mut s, "/toolchains/go/").expect("the bundle, a slash after");
    assert!(go.contains(&"/toolchains/go/bin/".to_string()), "{go:?}");
    assert_eq!(listed(&mut s, "/toolchains/go/bin"), Ok(vec!["/toolchains/go/bin/go".into()]));
}

#[test]
fn a_name_no_bundle_holds_is_enoent() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    assert_eq!(listed(&mut s, "/toolchains/*"), Err(ENOENT));
    assert_eq!(listed(&mut s, "/toolchains/*/"), Err(ENOENT));
    assert_eq!(listed(&mut s, "/toolchains/go/nothing"), Err(ENOENT));
    assert_eq!(children_status(&mut s, "/toolchains/*"), ENOENT, "the children form as well");
    let mut none = store_over(Vec::new());
    assert_eq!(listed(&mut none, "/toolchains"), Err(ENOENT), "no partition");
    let root = listed(&mut none, "/").expect("the root");
    assert!(!root.contains(&"/toolchains/".to_string()));
}

/// A file has nothing below it: its listing is ENOTDIR, not an empty one.
#[test]
fn a_file_of_a_bundle_is_enotdir() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    assert_eq!(listed(&mut s, "/toolchains/go/bin/go"), Err(ENOTDIR));
    assert_eq!(children_status(&mut s, "/toolchains/go/src/fmt.go"), ENOTDIR);
}

#[test]
fn a_refused_bundle_is_eio() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    refuse_toolchain(0);
    assert_eq!(listed(&mut s, "/toolchains/go"), Err(EIO));
    assert_eq!(listed(&mut s, "/toolchains/go/bin"), Err(EIO));
    assert_eq!(listed(&mut s, "/toolchains"), Ok(Vec::new()), "the top shows it no longer");
}

#[test]
fn an_answer_not_given_yet_is_said() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    fail_next_list(LIST_EIO);
    assert_eq!(listed(&mut s, "/toolchains"), Err(EAGAIN));
    let mut t = store_over(vec![go_bundle(&bytes(10))]);
    fail_reads(i64::from(EIO), 1);
    assert_eq!(listed(&mut t, "/toolchains/go"), Err(EIO), "a failed read, tried again later");
}

#[test]
fn a_listing_outside_the_bundles_is_unchanged() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    assert_eq!(listed(&mut s, "/nowhere"), Ok(Vec::new()));
    assert_eq!(listed(&mut s, "/toolchainsx"), Ok(Vec::new()));
}
