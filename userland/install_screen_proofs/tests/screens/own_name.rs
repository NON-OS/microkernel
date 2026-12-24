// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What a disk calls itself is shown as it has it, on every screen: a drive
//! named NONOS, in its model or its serial, gets no stroke through its O.

use install_screen_proofs::install::state::State;

use crate::cases::{cases, full_frame};
use crate::machine::disk;

/// A way to put a word into the model and serial of a disk.
type Way = fn(&str) -> (String, String);

/// The first row that differs between two frames of `make`, one with each
/// name on its disk, and the first column that does in it and the few under
/// it: where the first letter that is not the same stands.
fn parts_at(make: fn() -> State, names: [(&str, &str); 2]) -> Option<usize> {
    let [a, b] = names.map(|(model, serial)| {
        let mut s = make();
        let at = s.selected;
        let d = &mut s.disks[at];
        d.identity = disk(d.driver, model, serial, d.size, d.contents).identity;
        full_frame(&s, 1920, 1080, None).px
    });
    let differ: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
    let top = differ.first()? / 1920;
    differ.iter().take_while(|&&i| i / 1920 < top + 8).map(|i| i % 1920).min()
}

/// NONOS and NONOZ both part from NONOT at the fifth letter, unless one of
/// them is drawn with another second letter.
#[test]
fn a_disk_keeps_the_name_it_gives_itself() {
    let same = |make, of: fn(&str) -> (String, String)| {
        let [s, z, t] = ["NONOS", "NONOZ", "NONOT"].map(of);
        let at = |n: &(String, String)| parts_at(make, [(&n.0, &n.1), (&t.0, &t.1)]);
        at(&s).zip(at(&z)).map(|(s, z)| (s.abs_diff(z), s, z))
    };
    let mut seen = 0;
    for case in cases() {
        if (case.make)().selected_disk().is_none_or(|d| d.identity.is_none()) {
            continue;
        }
        let ways: [Way; 4] = [
            |w| (format!("{w} SSD"), "S1".into()),
            |w| (format!("{w}-SSD"), "S1".into()),
            |w| ("SSD".into(), format!("{w} TARGET")),
            |w| ("SSD".into(), format!("{w}-TARGET")),
        ];
        for of in ways {
            let Some((apart, s, z)) = same(case.make, of) else { continue };
            assert!(apart < 6, "{}: {:?} parts at {s}, not {z}", case.name, of("NONOS"));
            seen += 1;
        }
    }
    assert!(seen > 80, "{seen} names were shown");
}
