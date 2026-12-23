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

//! The screens from the first write to the receipt.

use install_screen_proofs::install::job::Job;
use install_screen_proofs::install::state::{Choice, Outcome, Screen, State};
use install_screen_proofs::install::tpm_owner::Owned;
use nonos_blk_client::Contents;
use nonos_disk::Install;

use super::chosen::{confirm, remove, update};
use super::{case, Case};
use crate::machine::state;

pub const WRITTEN: &[Case] = &[
    case("07_writing", true, || writing(confirm(Contents::OtherGpt, ""), 36)),
    case("07_writing_toolchains", true, || {
        let mut s = writing(confirm(Contents::OtherGpt, ""), 53);
        s.job.as_mut().expect("a job").copying = true;
        s
    }),
    case("07_writing_update", true, || writing(update(Choice::Update, true, ""), 82)),
    case("07_writing_update_toolchains", true, || {
        let mut s = writing(update(Choice::Update, true, ""), 12);
        s.job.as_mut().expect("a job").copying = true;
        s
    }),
    case("08_verifying", true, || {
        let mut s = writing(confirm(Contents::OtherGpt, ""), 71);
        s.screen = Screen::Verifying;
        s.job.as_mut().expect("a job").write_seconds = 21;
        s
    }),
    case("09_owner", false, || state(Screen::Owner)),
    case("10_installed", false, || done(state(Screen::Done), Some(Owned::Sealed))),
    case("10_installed_no_restart", true, || {
        let notice = Some("the kernel refused the restart: turn the computer off".into());
        let owned = Some(Owned::Stopped { errno: -5, done: 3 });
        State { notice, ..done(state(Screen::Done), owned) }
    }),
    case("10_updated", false, || done(update(Choice::Update, true, ""), None)),
    case("10_removed", false, || {
        let mut s = done(remove(Ok(())), None);
        s.outcome.as_mut().expect("made").bytes_written = 1_083_392;
        s
    }),
];

/// The write `s` is ready for, `percent` of the way.
pub fn writing(mut s: State, percent: u64) -> State {
    let p = s.prepared.take().expect("made").expect("a plan");
    let install = Install::new(p.planned, p.target).expect("a plan that holds together");
    let mut job = Job::writing(install, 62_000);
    job.done = job.total / 100 * percent;
    s.job = Some(job);
    s.screen = Screen::Writing;
    s
}

pub fn done(mut s: State, owned: Option<Owned>) -> State {
    s.screen = Screen::Done;
    s.owned = owned;
    s.outcome = Some(Outcome {
        disk_guid: *b"5D0F6A8E-93C1-4B7E-A2D4-0C6B1E97F358",
        partition_guid: *b"B81E4C20-7A5F-4D39-86EB-F4927D13A06C",
        bytes_written: 1_276_116_992,
        bytes_verified: 1_276_116_992,
        store_files: 214,
        seconds: 41,
        error: None,
        request: None,
        status: None,
        toolchains: Some("copied and read back".into()),
        stopped_by: None,
        sent: true,
        old_system: false,
    });
    s
}
