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
//! The Marketplace window asks this Terminal to start an app built and
//! The Terminal side of an app imported from another machine (ADR 0003,
//! unit 6). The kernel takes the enrol of a release root from the store
//! alone, and the store holds no FileSystem: so a START for an imported
//! app is answered with the files checked here against the listing
//! (command/builtin/dev/imported.rs), as ENROL with the publisher key and
//! the record the store asks the enrol with, or as REFUSED with the
//! sentence of the check. Once the person enrolled the root on the strip,
//! START_RELEASE hands `nonos dev run NAME` to a tab, which checks the
//! files again and starts them in the release form.

use nonos_libc::ipc_send;
use nonos_terminal_start::{answer, enrol, record, refused, Enrol, Status};

use super::types::Terminal;
use crate::command::builtin::dev::{checked_home, imported_home};

const NOT_ONE_PATH: &str = "The proof trailer is not one path at slot 0. Nothing was enrolled.";

impl Terminal {
    /// ENROL or REFUSED for the imported app `name`, to request `seq`.
    pub(super) fn store_enrol(&mut self, port: u32, seq: u32, name: &str) {
        let frame = match checked_home(self.cur(), name) {
            Ok(i) => match record(&i.checked.measurement, i.checked.caps, &i.checked.trailer) {
                Some(record) => enrol(seq, &Enrol { publisher: i.publisher, record }),
                None => refused(seq, NOT_ONE_PATH),
            },
            Err(sentence) => refused(seq, &sentence),
        };
        let _ = ipc_send(port as u64, &frame);
    }

    /// START_RELEASE for `name`: the run handed to a tab, or NotInstalled
    /// for a name that is not an imported app. True when a tab changed.
    pub(super) fn store_release(&mut self, port: u32, seq: u32, name: &[u8]) -> bool {
        let name = core::str::from_utf8(name).unwrap_or("");
        let (status, changed) = match imported_home(self.cur(), name) {
            true => self.hand_run(name),
            false => (Status::NotInstalled, false),
        };
        let _ = ipc_send(port as u64, &answer(seq, status));
        changed
    }
}
