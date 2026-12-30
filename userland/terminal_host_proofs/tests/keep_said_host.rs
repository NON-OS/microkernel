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

//! A keep that no drive took: vfs answers ENODEV once the drive holding the
//! store is pulled out (capsule_vfs blk/store_write.rs), the vfs client
//! names it, and `nox keep` says it in plain words. Every other reason is
//! said as the client names it.

#[path = "../../app_skeleton/src/clients/vfs/errmsg.rs"]
mod errmsg;
#[path = "../../capsule_terminal/src/command/builtin/nox/keep_said.rs"]
mod keep_said;

use errmsg::{errmsg, read_refused};
use keep_said::refused;

const ENODEV: i32 = -19;

#[test]
fn a_keep_no_drive_took_says_the_drive_was_removed() {
    assert_eq!(errmsg(ENODEV), "drive removed");
    assert_eq!(
        refused(errmsg(ENODEV), Some(true)),
        b"The drive was removed; the file was not saved"
    );
}

#[test]
fn every_other_reason_is_said_as_the_client_names_it() {
    for status in [-2, -5, -13, -28, -99] {
        for keeps in [Some(true), None] {
            assert_eq!(refused(errmsg(status), keeps), errmsg(status).as_bytes(), "{status}");
        }
    }
}

#[test]
fn a_read_from_a_drive_pulled_out_stays_the_read_failure() {
    assert_eq!(read_refused(ENODEV), "vfs read failed");
}

#[test]
fn the_keep_says_its_refusal_through_the_words() {
    let keep = include_str!("../../capsule_terminal/src/command/builtin/nox/keep.rs");
    assert!(keep.contains("state.scrollback.push_error(refused(e, nonos_libc::keeping()));"));
}

/// On a start that keeps nothing vfs refuses every keep (capsule_vfs
/// persist_gate.rs, EACCES): the line says keeping is shut, as Files does,
/// not a bare "access denied".
#[test]
fn a_keep_on_a_start_that_keeps_nothing_says_keeping_is_shut() {
    const EACCES: i32 = -13;
    assert_eq!(refused(errmsg(EACCES), Some(false)), keep_said::SHUT);
    assert!(keep_said::SHUT.starts_with(b"Keeping is shut"));
}
