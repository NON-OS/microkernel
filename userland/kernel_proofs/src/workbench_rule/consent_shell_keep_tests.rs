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

//! The shell half of the kept list, pinned against the kernel and the
//! store it leans on: the sealed list has one length whatever it holds, so
//! the store replaces it in place; a hand-over opens enrolment whatever the
//! kernel made of the bytes, so the shell holds back a list it cannot read;
//! and the shell carries the bytes with no key and no kernel call of its own.

use super::consent_sources::code;
use crate::security::release_roots::sealed_rule::{encode, BODY_LEN};

const RESTORE: &str = include_str!("../../../../src/security/dev_roots/restore.rs");
const PLACE: &str = include_str!("../../../capsule_desktop_shell/src/state/roots/place.rs");
const HAND: &str = include_str!("../../../capsule_desktop_shell/src/server/roots/hand.rs");
/// Every file of the shell that touches the kept list, read as one text.
const SHELL: &str = concat!(
    include_str!("../../../capsule_desktop_shell/src/state/roots/files.rs"),
    include_str!("../../../capsule_desktop_shell/src/state/roots/found.rs"),
    include_str!("../../../capsule_desktop_shell/src/state/roots/keep.rs"),
    include_str!("../../../capsule_desktop_shell/src/state/roots/pace.rs"),
    include_str!("../../../capsule_desktop_shell/src/state/roots/seen.rs"),
    include_str!("../../../capsule_desktop_shell/src/state/roots/standing.rs"),
    include_str!("../../../capsule_desktop_shell/src/state/roots/step.rs"),
    include_str!("../../../capsule_desktop_shell/src/server/roots/disk.rs"),
    include_str!("../../../capsule_desktop_shell/src/server/roots/hand.rs"),
    include_str!("../../../capsule_desktop_shell/src/server/roots/keep.rs"),
    include_str!("../../../capsule_desktop_shell/src/server/roots/tick.rs"),
    include_str!("../../../capsule_desktop_shell/src/keyring_client/roots.rs"),
);

#[test]
fn a_sealed_list_has_one_length_so_the_store_replaces_it_in_place() {
    // No root and a root: the same body, so every write after the first
    // is the replace of a record of the same length.
    let none = encode(1, &[]).expect("an empty list");
    assert_eq!((none.len(), BODY_LEN + 32), (BODY_LEN, 1021));
    let wire = include_str!("../../../nonos_lock/src/roots_wire.rs");
    assert!(code(wire).contains("pub const ROOTS_MAX: usize = 2048;"));
    const { assert!(BODY_LEN + 32 <= 2048, "a sealed list does not fit a hand-over") };
    let rules = code(include_str!("../../../capsule_vfs/src/blk/store_rules.rs"));
    assert!(
        rules.contains("if entry_len != data_len as u64 {\n        return Err(BlkError::Exists);")
    );
}

#[test]
fn the_list_is_kept_under_one_name_in_the_tree_of_the_shell() {
    assert!(code(PLACE).contains("pub const PATH: &[u8] = b\"/nonos/lock/release-roots.sealed\";"));
    let trees = code(include_str!("../../../capsule_vfs/src/store/owned/trees.rs"));
    assert!(trees.contains("Tree { path: \"/nonos/lock\", owners: SHELL },"));
    let shell = code(SHELL);
    assert_eq!(shell.matches("release-roots").count(), 0, "a second name for the list");
    for other in ["vfs::rename", "store_remove", ".tmp", "/nonos/consent"] {
        assert!(!shell.contains(other), "the shell reaches for {other}");
    }
}

#[test]
fn a_refused_list_still_opens_enrolment_so_the_shell_holds_back_what_it_cannot_read() {
    // The kernel settles the boot whatever it found in what was given.
    let r = code(RESTORE);
    let once = r.find("let (got, key) = restore(given);\n    GATE.settle(key);").unwrap();
    assert!(once < r.find("return (refused(\"its length is not").unwrap());
    // So the arm that holds a list back makes no call of the keyring.
    let hand = code(HAND);
    let held = hand.find("Step::Withhold(why) => {").expect("the withhold arm moved");
    let handed = hand.find("Step::Hand(handed) => {").expect("the hand arm moved");
    assert!(held < handed && !hand[held..handed].contains("keyring_client"));
    assert_eq!(hand.matches("keyring_client::roots::load(").count(), 1);
}

#[test]
fn the_write_goes_through_the_check_and_the_rounds_wait_the_short_budget() {
    // The one write of the server passes the check held for the boot.
    let keep = code(include_str!("../../../capsule_desktop_shell/src/server/roots/keep.rs"));
    assert!(keep.contains("match write(&mut Disk, ctx.roots.guard(), bytes, ROOTS_MAX) {"));
    assert_eq!(keep.matches("write(&mut Disk").count(), 1);
    let rule = code(include_str!("../../../capsule_desktop_shell/src/state/roots/keep.rs"));
    let pass = rule.find("guard.pass(files)?;").expect("the check left the write");
    assert!(pass < rule.find("files.make_dirs();").unwrap());
    assert!(pass < rule.find("files.unlink();").unwrap());
    // The codes the check leans on are those of the store.
    let status = code(include_str!("../../../capsule_vfs/src/blk/status.rs"));
    assert!(status.contains("BlkError::NoService => 1,"));
    assert!(status.contains("BlkError::BadContainer => 9,"));
    // What the shell asks on its own, on its frame loop thread, waits
    // 300 ms, as its asks of vfs do.
    let ring = code(include_str!("../../../capsule_desktop_shell/src/keyring_client/roots.rs"));
    assert!(ring.contains("const TIMEOUT_MS: u64 = 300;"));
    let vfs = code(include_str!("../../../capsule_desktop_shell/src/vfs_client/constants.rs"));
    assert!(vfs.contains("pub const TIMEOUT_MS: u64 = 300;"));
    let disk = code(include_str!("../../../capsule_desktop_shell/src/server/roots/disk.rs"));
    assert!(disk.contains("vfs::read_file_within(mk_getpid(), PATH, most, ASK_MS)"));
    assert!(!disk.contains("vfs::lookup(") && !disk.contains("vfs::read_file("));
}

#[test]
fn the_shell_carries_the_bytes_with_no_key_and_no_kernel_call() {
    let shell = code(SHELL);
    for reach in
        ["kept_roots", "mk_restore", "mk_read_kept", "call_raw", "hmac", "seal(", "decode("]
    {
        assert!(!shell.contains(reach), "the shell reaches {reach}");
    }
    // A restore keeps nothing for op 15: only a new seal is offered for a
    // write, so a boot that enrols nothing writes nothing.
    assert!(!code(RESTORE).contains("keep("), "a restored list is offered back for a write");
}
