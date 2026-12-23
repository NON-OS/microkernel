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

//! A machine that ends a boot by the kernel's own two orders and records
//! every step. CPUs halt at the stop, at the NMI or never, and any one part
//! of the wipe can fail.

use super::end_order::{end, Machine};
use super::last_words::Wiped;
use super::wipe_order::wipe;

#[derive(Clone, Copy, Default)]
pub struct Rig {
    /// How many times the others are asked before they have halted.
    pub halts_after: u32,
    /// The part of the wipe that fails.
    pub fails: Option<&'static str>,
}

pub struct Run {
    pub steps: Vec<String>,
    pub wiped: Wiped,
}

pub(super) struct Host {
    rig: Rig,
    asked: u32,
    steps: Vec<String>,
}

impl Host {
    fn did(&mut self, step: &str) {
        self.steps.push(step.to_string());
    }

    pub(super) fn part(&mut self, step: &str) -> bool {
        self.did(step);
        self.rig.fails != Some(step)
    }
}

/// The boot ended on `rig`.
pub fn run(rig: Rig) -> Run {
    let mut host = Host { rig, asked: 0, steps: Vec::new() };
    let wiped = end(&mut host);
    Run { steps: host.steps, wiped }
}

impl Machine for Host {
    type Way = &'static str;
    type Wiped = Wiped;
    type Gone = Wiped;

    fn leave(&mut self) {
        self.did("flush");
    }
    fn read_way(&mut self) -> &'static str {
        self.did("read way");
        "the way read"
    }
    fn mask_interrupts(&mut self) {
        self.did("mask");
    }
    fn stop_begins(&mut self) {
        self.did("stop begins");
    }
    fn stop_others(&mut self) {
        self.did("stop");
    }
    fn others_halted(&mut self) -> bool {
        self.did("halted?");
        self.asked += 1;
        self.asked > self.rig.halts_after
    }
    fn halt_by_nmi(&mut self) {
        self.did("nmi");
    }
    fn all_halted(&mut self) {
        self.did("alone");
    }
    fn wipe(&mut self, halted: bool) -> Wiped {
        if wipe(self, halted) {
            Wiped::Whole
        } else {
            Wiped::Partly
        }
    }
    fn enter(&mut self, way: &'static str, wiped: Wiped) -> Wiped {
        assert_eq!(way, "the way read");
        self.did("S5");
        wiped
    }
    fn say(&mut self, line: &'static [u8]) {
        self.did(std::str::from_utf8(line).unwrap());
    }
}
