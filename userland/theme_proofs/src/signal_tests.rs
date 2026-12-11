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

//! Every signal colour reads on every ground of its scheme: body contrast in
//! Ink and Paper, seven to one in high contrast, and the five are distinct.

use crate::design::roles::{Roles, HIGH_CONTRAST, INK, PAPER};
use crate::design::signal::{Signals, ALL, HIGH_CONTRAST_SIGNALS, INK_SIGNALS, PAPER_SIGNALS};
use crate::wcag::{ratio, BODY};

fn holds(name: &str, r: &Roles, s: &Signals, min: f64) {
    for sig in ALL {
        for g in [r.ground, r.surface, r.raised] {
            let got = ratio(s.of(sig), g);
            assert!(got >= min, "{name} {sig:?}: {:08X} on {g:08X} is {got:.2}:1", s.of(sig));
        }
    }
    let mut seen: Vec<u32> = ALL.iter().map(|x| s.of(*x)).collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), ALL.len(), "{name}: two signals share a colour");
}

#[test]
fn every_signal_reads_on_every_ground() {
    holds("ink", &INK, &INK_SIGNALS, BODY);
    holds("paper", &PAPER, &PAPER_SIGNALS, BODY);
    holds("high contrast", &HIGH_CONTRAST, &HIGH_CONTRAST_SIGNALS, 7.0);
}
