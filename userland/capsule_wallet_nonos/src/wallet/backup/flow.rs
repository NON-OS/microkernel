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

//! Where a backup is, and what each answer of the keyring moves it to.
//! Pure but for the disk it is handed, so the screen proofs drive it.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_backup::disk::{finish, stage, Disk};
use nonos_backup::job::Done;
use nonos_backup::wire::MAX_PASSWORD;
use zeroize::Zeroize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Step {
    #[default]
    Form,
    /// The keyring makes the file.
    Making,
    /// The file is written and read back; the keyring opens it once.
    Checking,
    Saved,
    /// The saved file is to be opened again: the password typed anew.
    Retype,
    /// The keyring opens the saved file under it.
    Reopening,
    /// It opened and holds this wallet's words.
    Opens,
    /// The window locked meanwhile: the answer is fetched and dropped.
    Dropped,
    /// Stopped, and why; nothing was named the backup.
    Stopped(&'static str),
}

#[derive(Default)]
pub struct Flow {
    pub step: Step,
    pub password: String,
    pub again: String,
    /// 0 the password, 1 typed again.
    pub focus: u8,
    /// Why the form was not taken, said above it.
    pub said: Option<&'static str>,
    /// When the keyring was asked, for the seconds the screen counts.
    pub since_ms: i64,
}

impl Flow {
    /// Both passwords gone from memory, the form as new.
    pub fn wipe(&mut self) {
        self.password.zeroize();
        self.again.zeroize();
        self.focus = 0;
        self.said = None;
    }

    pub fn busy(&self) -> bool {
        matches!(self.step, Step::Making | Step::Checking | Step::Reopening | Step::Dropped)
    }

    /// Whether the keyring has had longer than LIMIT_MS for this step.
    pub fn overdue(&self, now_ms: i64) -> bool {
        self.busy() && late(self.since_ms, now_ms)
    }

    /// The keyring never answered: what was asked did not happen.
    pub fn silent(&mut self) {
        self.wipe();
        self.step = match self.step {
            Step::Reopening => Step::Retype,
            Step::Dropped => Step::Form,
            _ => Step::Stopped(SILENT),
        };
        self.said = (self.step == Step::Retype).then_some(NOT_OPENED);
    }

    /// The lock: no password stays, so a file on its way is not finished.
    pub fn drop_it(&mut self) {
        self.wipe();
        self.step = if self.busy() { Step::Dropped } else { Step::Form };
    }

    /// One more character in the field on show.
    pub fn typed(&mut self, ch: char) {
        type_into(if self.focus == 0 { &mut self.password } else { &mut self.again }, ch);
    }
}

/// Whether a password takes `ch` as typed: ASCII, or a letter of a layout
/// that has more. The codes of the arrow and function keys are neither.
pub fn takes(ch: char) -> bool {
    nonos_backup::normal::takes(ch)
}

/// One more character, never in a buffer that grows: growing would leave
/// what was typed so far behind in the heap.
pub fn type_into(field: &mut String, ch: char) {
    if field.capacity() < MAX_PASSWORD {
        field.zeroize();
        field.reserve_exact(MAX_PASSWORD);
    }
    if field.len() + ch.len_utf8() <= MAX_PASSWORD {
        field.push(ch);
    }
}

/// The last character taken back, and nothing of it left on the stack.
pub fn untype(field: &mut String) {
    if let Some(ch) = field.pop() {
        let mut gone = [0u8; 4];
        let _ = ch.encode_utf8(&mut gone);
        gone.zeroize();
    }
}

/// How long a step may wait on the keyring: Argon2id at 64 MiB takes
/// seconds, so two minutes is a keyring that stopped, not a slow one.
pub const LIMIT_MS: u64 = 120_000;

/// Whether what began at `since_ms` had longer than that.
pub fn late(since_ms: i64, now_ms: i64) -> bool {
    now_ms.saturating_sub(since_ms) > LIMIT_MS as i64
}
pub const SILENT: &str =
    "The keyring stopped answering, so the backup was not made. Nothing was saved.";
const NOT_OPENED: &str =
    "The keyring stopped answering, so the file was not opened. The backup is as it was.";

const OTHER: &str = "The file opened, but holds other words than this wallet's. Nothing was saved.";
const NOT_THIS: &str =
    "This backup opens, but holds other words than this wallet's. Save a new one.";
pub const NOT_READ: &str = "The backup file could not be read just now. Try again.";
const NOT_MADE: &str = "The keyring could not make the file. Nothing was saved.";

/// The keyring's answer `done`: the file it made is written and read back,
/// and what was read is returned to be opened once; a check that holds the
/// wallet's words makes it the backup. Anything else stops the save.
pub fn answered(flow: &mut Flow, done: Done, disk: &mut dyn Disk) -> Option<Vec<u8>> {
    let next = match (flow.step, done) {
        (Step::Making, Done::File(f)) => match stage(disk, &f) {
            Ok(back) => {
                flow.step = Step::Checking;
                return Some(back);
            }
            Err(stop) => Step::Stopped(stop.said()),
        },
        (Step::Checking, Done::Same) => match finish(disk) {
            Ok(()) => Step::Saved,
            Err(stop) => Step::Stopped(stop.said()),
        },
        (Step::Checking, Done::Other) => Step::Stopped(OTHER),
        (Step::Checking, Done::Refused(r)) => Step::Stopped(r.said()),
        (Step::Reopening, Done::Same) => Step::Opens,
        (Step::Reopening, d) => {
            flow.wipe();
            flow.said = Some(match d {
                Done::Refused(r) => r.said(),
                Done::Other => NOT_THIS,
                _ => NOT_READ,
            });
            flow.step = Step::Retype;
            return None;
        }
        (Step::Dropped, _) => Step::Form,
        (Step::Making | Step::Checking, _) => Step::Stopped(NOT_MADE),
        (step, _) => step,
    };
    flow.step = next;
    flow.wipe();
    None
}
