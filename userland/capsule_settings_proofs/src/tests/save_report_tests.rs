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

//! The words a person reads when a change in Settings was not stored.

use super::hydrate_rig::STATUS_CAP;
use crate::ipc::error::IpcError;
use crate::ipc::save_report::save_report;

const EVERY: [IpcError; 7] = [
    IpcError::NotFound,
    IpcError::SendFailed,
    IpcError::RecvTimeout,
    IpcError::ShortReply,
    IpcError::BadHeader,
    IpcError::Status(1),
    IpcError::KindMismatch,
];

#[test]
fn every_save_report_says_the_change_was_not_saved_and_fits_the_strip() {
    for (i, err) in EVERY.into_iter().enumerate() {
        let said = save_report(err);
        assert!(said.starts_with(b"Not saved: "), "row {i}");
        assert!(said.len() <= STATUS_CAP, "row {i}");
    }
}

/* The strip once read "ipc send failed", "bad header" and "kind mismatch":
 * the transport's words, which tell a person nothing. */
#[test]
fn no_save_report_uses_the_transports_words() {
    for (i, err) in EVERY.into_iter().enumerate() {
        let said = core::str::from_utf8(save_report(err)).unwrap();
        for word in ["ipc", "header", "kind", "mismatch", "short reply"] {
            assert!(!said.contains(word), "row {i} says {said:?}");
        }
    }
}
