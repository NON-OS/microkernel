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

//! The ending flag of a group (adr/0006-clang-lld-image-bound-tool-children.md,
//! the backstop): a flag set on the switch path is found by init in every
//! order of the flag and its count against the swap and scan of init; a
//! count made before its flag can be lost.

#[derive(Clone, Copy)]
enum Step {
    Flag,
    Count,
    Swap,
    Scan,
}

/// Whether init finds the flag in this pass or is left a count for the next.
fn found(flagger: [Step; 2], picks: [bool; 4]) -> bool {
    let init = [Step::Swap, Step::Scan];
    let (mut f, mut i) = (0, 0);
    let (mut flag, mut count, mut seen) = (false, 0u32, false);
    for take_flagger in picks {
        let step = if (take_flagger && f < 2) || i == 2 {
            f += 1;
            flagger[f - 1]
        } else {
            i += 1;
            init[i - 1]
        };
        match step {
            Step::Flag => flag = true,
            Step::Count => count += 1,
            Step::Swap => count = 0,
            Step::Scan => seen = flag,
        }
    }
    seen || count > 0
}

fn every_order(flagger: [Step; 2]) -> bool {
    (0..16u8).all(|m| found(flagger, core::array::from_fn(|k| m & (1 << k) != 0)))
}

#[test]
fn a_flag_then_its_count_is_found_by_init_in_every_order() {
    assert!(every_order([Step::Flag, Step::Count]));
}

#[test]
fn a_count_before_its_flag_can_be_lost() {
    assert!(!every_order([Step::Count, Step::Flag]));
}
