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

//! Granting and withdrawing, when the review screen commits.

use nonos_app_skeleton::clients::vfs;
use nonos_libc::{
    mk_getpid, mk_local_consent_grant, mk_local_consent_revoke, slice::bytes::debug_line,
};
use nonos_policy_proto::setup_record::{CONSENT_PATH, CONSENT_STAGED_PATH, SETUP_DIR};

/// What a commit does with the consent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Grant, hold the token for the installer to carry to the disk it
    /// writes, and keep it on this disk where its store keeps it.
    Carry,
    /// Grant for this boot alone: nothing is written.
    ThisBoot,
    /// Withdraw, and keep zeros where the token was.
    Withdraw,
    Nothing,
}

/// `install` is the mode of setup: Install keeps the answers on the disk the
/// installer writes, Amnesic keeps nothing. Install grants again a consent
/// given on an earlier boot, so the disk it writes carries that one too.
pub fn act(allow: bool, was_allowed: bool, install: bool) -> Act {
    match (allow, was_allowed, install) {
        (true, _, true) => Act::Carry,
        (true, false, false) => Act::ThisBoot,
        (false, true, _) => Act::Withdraw,
        _ => Act::Nothing,
    }
}

/// Apply what the person chose.
pub fn apply(allow: bool, was_allowed: bool, install: bool) {
    match act(allow, was_allowed, install) {
        Act::Carry => carry(),
        Act::ThisBoot => {
            let _ = mk_local_consent_grant();
        }
        Act::Withdraw => {
            let _ = mk_local_consent_revoke();
            // Zeros prove nothing, so the next boot restores nothing. One
            // not kept leaves the old token, and is said (NKA-2026-128).
            if !store(&[0u8; 32]) {
                say(b"[SETUP] the withdrawal was not kept on disk: the next boot restores it\n");
            }
        }
        Act::Nothing => {}
    }
}

/// A machine with no key to keep consent with gets it for this boot only,
/// and nothing is written that could be mistaken for more. The token held
/// for the installer is in memory, gone at shutdown; the installed disk
/// restores it on its first boot.
fn carry() {
    let Ok(Some(token)) = mk_local_consent_grant() else {
        return;
    };
    let (held, kept) = (stage(&token), store(&token));
    match (held, kept) {
        (true, _) => say(b"[SETUP] local-build consent held for the installer\n"),
        (false, true) => say(b"[SETUP] local-build consent not held for the installer: \
                                the disk it writes runs only NONOS software\n"),
        (false, false) => {
            say(b"[SETUP] local-build consent was not kept on disk: it holds for this boot only\n")
        }
    }
}

fn stage(token: &[u8; 32]) -> bool {
    let pid = mk_getpid();
    let _ = vfs::mkdir(pid, b"/nonos");
    let _ = vfs::mkdir(pid, SETUP_DIR);
    let _ = vfs::unlink(pid, CONSENT_STAGED_PATH);
    vfs::write_file(pid, CONSENT_STAGED_PATH, token).is_ok()
}

/*
 * The disk cannot drop a record, only overwrite one of the same length, and
 * only by the owner of the file. A token loaded from an earlier boot belongs to
 * nobody, so it is unlinked first and written afresh, which makes it this
 * capsule to persist over the old record. An absent token, or a
 * directory already made, fails those first three and is no fault: the
 * write and the persist are what say whether the record is kept.
 */
pub(super) fn store(bytes: &[u8; 32]) -> bool {
    let pid = mk_getpid();
    let _ = vfs::unlink(pid, CONSENT_PATH);
    let _ = vfs::mkdir(pid, b"/nonos");
    let _ = vfs::mkdir(pid, b"/nonos/consent");
    vfs::write_file(pid, CONSENT_PATH, bytes).is_ok() && vfs::persist(pid, CONSENT_PATH).is_ok()
}

fn say(line: &[u8]) {
    let _ = debug_line(line);
}
