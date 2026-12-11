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

//! The openat2 fuzz target inputs that ran for 14 to 75 s of CPU before
//! the path walk was bounded (fuzz/regressions/openat2), replayed through
//! the checks of the target: each must finish in under 10 ms.

use std::time::{Duration, Instant};

use super::openat2::fuzz_one::one;

const SLOW: [(&str, &[u8]); 4] = [
    ("1a8f8cc5, 897 B", include_bytes!("../../../../fuzz/regressions/openat2/slow-unit-1a8f8cc5")),
    ("db56f456, 1027 B", include_bytes!("../../../../fuzz/regressions/openat2/slow-unit-db56f456")),
    ("0f2be172, 1664 B", include_bytes!("../../../../fuzz/regressions/openat2/slow-unit-0f2be172")),
    ("94fdc21d, 1904 B", include_bytes!("../../../../fuzz/regressions/openat2/slow-unit-94fdc21d")),
];

#[test]
fn every_input_that_once_ran_for_seconds_answers_within_10_ms() {
    for (name, input) in SLOW {
        let mut best = Duration::MAX;
        for _ in 0..3 {
            let t = Instant::now();
            one(input);
            best = best.min(t.elapsed());
        }
        assert!(best < Duration::from_millis(10), "{name}: {best:?}");
    }
}
