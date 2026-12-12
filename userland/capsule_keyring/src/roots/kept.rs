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

//! The kept release roots as the keyring holds them between the shell and
//! the kernel, with no I/O: the hand-over once a boot, the newest sealed
//! bytes read from the kernel, and the give-up when no hand-over comes.
//! The bytes are carried, never read: the kernel seal is the only check.

use alloc::vec::Vec;

use nonos_lock::roots_wire::{Handed, E_IO};
use nonos_lock::wire::{E_ACCES, E_EXIST, E_INVAL, OK};

/// How long after the keyring starts the shell has to hand the file over:
/// the setup wait for the disk (30 s), and as long again for the shell to
/// start and read it.
pub const HANDOVER_MS: u64 = 60_000;

const EACCES: i64 = -13;
const EALREADY: i64 = -114;
const EIO: i64 = -5;

/// The record written once when no hand-over came in time.
pub const GAVE_UP: &[u8] = b"[KEYRING] no kept release roots were handed over within 60 s: \
enrolment of release apps stays shut this boot, since a file held back would look like none\n";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Settled {
    Waiting,
    Handed,
    GaveUp,
}

pub struct Kept {
    settled: Settled,
    started_ms: u64,
    latest: Option<(Vec<u8>, u64)>,
}

impl Kept {
    pub fn new(now_ms: u64) -> Kept {
        Kept { settled: Settled::Waiting, started_ms: now_ms, latest: None }
    }

    /// The shell hands over the file or no file: `restore` is the kernel
    /// op 14, asked once a boot and never after the give-up. The status
    /// and the roots restored.
    pub fn load(
        &mut self,
        handed: Handed<'_>,
        restore: impl FnOnce(Option<&[u8]>) -> Result<u64, i64>,
    ) -> (i32, u32) {
        if self.settled != Settled::Waiting {
            return (E_EXIST, 0);
        }
        self.settled = Settled::Handed;
        let bytes = match handed {
            Handed::NoFile => None,
            Handed::File(b) => Some(b),
        };
        match restore(bytes) {
            Ok(n) => (OK, u32::try_from(n).unwrap_or(u32::MAX)),
            Err(EACCES) => (E_ACCES, 0),
            Err(EALREADY) => (E_EXIST, 0),
            Err(EIO) => (E_IO, 0),
            Err(_) => (E_INVAL, 0),
        }
    }

    /// One loop turn: once handed, one ask of the kernel (op 15, `read`)
    /// for bytes newer than those held; before, the give-up once the
    /// bound has passed. The record to write, when there is one.
    pub fn tick(
        &mut self,
        now_ms: u64,
        read: impl FnOnce(u64) -> Option<(Vec<u8>, u64)>,
    ) -> Option<&'static [u8]> {
        match self.settled {
            Settled::Handed => {
                let held = self.latest.as_ref().map_or(0, |(_, g)| *g);
                if let Some(newer) = read(held) {
                    self.latest = Some(newer);
                }
                None
            }
            Settled::Waiting if now_ms.saturating_sub(self.started_ms) >= HANDOVER_MS => {
                self.settled = Settled::GaveUp;
                Some(GAVE_UP)
            }
            _ => None,
        }
    }

    /// What the shell is to write, against the generation it last wrote:
    /// the newer bytes and their generation, or `written` and none.
    pub fn state(&self, written: u64) -> (u64, &[u8]) {
        match &self.latest {
            Some((bytes, g)) if *g != written => (*g, bytes),
            _ => (written, &[]),
        }
    }
}
