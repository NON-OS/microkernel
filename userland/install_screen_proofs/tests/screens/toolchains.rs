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

//! What is said of the toolchains, and of a disk an install stopped on, fits
//! with the longest reason there is.

use install_screen_proofs::install::state::{Outcome, State};
use nonos_disk::{NoTools, WriteError};

use crate::again::case;
use crate::cases::full_frame;
use crate::plans::cleared;
use crate::reasons::every_reason;
use crate::said::fits;

#[test]
fn every_reason_for_no_toolchains_fits_the_confirm_screen_and_the_receipt() {
    for why in every_reason() {
        let mut s = case("04_erase_longest");
        let Some(Ok(p)) = &mut s.prepared else { panic!("a plan") };
        p.planned.without = Some(why);
        fits(&format!("confirm, {why}"), &s);
    }
    for why in every_reason() {
        let mut s = case("05_update");
        cleared(&mut s, why);
        fits(&format!("update, {why}"), &s);
    }
    for why in every_reason() {
        let mut s = case("10_updated");
        let said = format!("the old ones cleared; {why}");
        s.outcome.as_mut().expect("a receipt").toolchains = Some(said);
        fits(&format!("receipt of an update, {why}"), &s);
    }
    for why in every_reason() {
        let mut s = case("10_installed_no_restart");
        s.outcome.as_mut().expect("a receipt").toolchains = Some(format!("{why}"));
        fits(&format!("receipt, {why}"), &s);
    }
}

/// From the first row that differs between the two to the last.
fn changed(a: &State, b: &State) -> usize {
    let [a, b] = [a, b].map(|s| full_frame(s, 1280, 720, None).px);
    let rows = || a.chunks(1280).zip(b.chunks(1280));
    let first = rows().position(|(a, b)| a != b);
    let last = rows().enumerate().filter(|(_, (a, b))| a != b).last();
    first.zip(last).map_or(0, |(first, (last, _))| last - first + 1)
}

/// What is said of them is on the screen: the plan, the copy as it runs and
/// the receipt each draw something else when it changes.
#[test]
fn the_plan_the_copy_and_the_receipt_say_what_becomes_of_them() {
    let mut plan = case("04_erase");
    let Some(Ok(p)) = &mut plan.prepared else { panic!("a plan") };
    p.planned.without = Some(NoTools::TooSmall);
    assert!(changed(&case("04_erase"), &plan) > 0, "the plan");
    let mut update = case("05_update");
    cleared(&mut update, NoTools::Unlisted);
    let cleared = full_frame(&update, 1280, 720, None).px;
    let Some(Ok(p)) = &mut update.prepared else { panic!("a plan") };
    p.planned.without = None;
    assert!(full_frame(&update, 1280, 720, None).px != cleared, "the list an update clears");
    for name in ["07_writing_toolchains", "07_writing_update_toolchains"] {
        let mut copy = case(name);
        copy.job.as_mut().expect("a job").copying = false;
        assert!(changed(&case(name), &copy) > 25, "{name}: the copy and its rate");
    }
    let mut receipt = case("10_installed");
    receipt.outcome.as_mut().expect("a receipt").toolchains = None;
    assert!(changed(&case("10_installed"), &receipt) > 0, "the receipt");
}

#[test]
fn every_stop_fits_the_failed_screen() {
    for name in ["11_stopped", "11_stopped_read_back", "11_stopped_update"] {
        for sent in [true, false] {
            for by in [WriteError::TargetChanged, WriteError::TargetKept] {
                let mut s = case(name);
                let o = s.outcome.as_mut().expect("it stopped");
                *o = Outcome { sent, stopped_by: Some(by), ..case(name).outcome.expect("same") };
                fits(&format!("{name}, {by}, sent {sent}"), &s);
            }
        }
    }
}
