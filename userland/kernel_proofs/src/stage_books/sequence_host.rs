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
//! A record of each call of a staged load, for `sequence.rs` as the kernel
//! builds it: every step pushes its name, and the one named in `refuse`
//! refuses (`sequence_tests.rs`).

#[path = "../../../../src/syscall/microkernel/capsule_load/staged/sequence.rs"]
pub(super) mod sequence;

use sequence::{over_run, Begun, OverRun, Steps};

pub(super) const ORDER: [&str; 14] = [
    "admit",
    "take",
    "copy",
    "refusals",
    "keep",
    "pace",
    "claim",
    "stage",
    "back",
    "start",
    "image",
    "attest_again",
    "spawn",
    "finish",
];

#[derive(Default)]
pub(super) struct Record {
    pub(super) calls: Vec<&'static str>,
    pub(super) refuse: Option<&'static str>,
}

impl Record {
    fn step(&mut self, name: &'static str) -> Result<(), i64> {
        self.calls.push(name);
        if self.refuse == Some(name) {
            Err(-1)
        } else {
            Ok(())
        }
    }
}

impl Steps for Record {
    type Call = ();
    type Ticket = u8;
    type Records = ();
    type Cleared = ();
    type Staged = ();
    fn admit(&mut self) -> Result<(), i64> {
        self.step("admit")
    }
    fn take(&mut self, (): &()) -> Result<u8, i64> {
        self.step("take").map(|()| 7)
    }
    fn copy(&mut self) -> Result<(), i64> {
        self.step("copy")
    }
    fn refusals(&mut self, (): &(), (): &()) -> Result<(), i64> {
        self.step("refusals")
    }
    fn keep(&mut self, _: &u8, (): ()) -> Result<(), i64> {
        self.step("keep")
    }
    fn pace(&mut self, _: &u8) -> Result<(), i64> {
        self.step("pace")
    }
    fn claim(&mut self, _: &u8) -> Result<u64, i64> {
        self.step("claim").map(|()| 0x1000)
    }
    fn stage(&mut self, _: &mut u8) -> Result<(), i64> {
        self.step("stage")
    }
    fn back(&mut self, _: &u8) -> Result<(), i64> {
        self.step("back")
    }
    fn start(&mut self, t: &mut u8, at: u64, _: Begun<Self>) -> Result<u32, i64> {
        assert_eq!((*t, at), (7, 0x1000), "the ticket and the run of this call");
        self.step("start")?;
        over_run(&mut Over(self))
    }
    fn finish(&mut self, t: u8) {
        assert_eq!(t, 7);
        self.calls.push("finish");
    }
}

struct Over<'r>(&'r mut Record);

impl OverRun for Over<'_> {
    type Parent = ();
    fn image(&mut self) -> Result<(), i64> {
        self.0.step("image")
    }
    fn attest_again(&mut self) -> Result<(), i64> {
        self.0.step("attest_again")
    }
    fn spawn(&mut self, (): ()) -> Result<u32, i64> {
        self.0.step("spawn").map(|()| 42)
    }
}
