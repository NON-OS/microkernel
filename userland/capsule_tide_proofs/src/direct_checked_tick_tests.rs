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
//! `Checked::open` progress: the counts the capsule whole-file check
//! lines and its measured rate come from.

use crate::checked::Checked;
use crate::direct_checked_tests::{disk, model};
use nonos_hash::sha256;

/// The whole-file check says how far it has come after each run it reads:
/// the bytes done rise with every run and end at the length of the model, so the
/// capsule progress lines and its measured rate come from real counts.
#[test]
fn the_check_ticks_every_run_up_to_the_whole_file() {
    let file = model(9 * (1 << 20) + 7);
    let (d, _) = disk(&file, None);
    let mut seen = Vec::new();
    let opened = Checked::open(d, &[(file.len() as u64, sha256(&file))], &mut |done, total| {
        seen.push((done, total))
    });
    assert!(opened.is_ok());
    assert!(seen.len() > 1, "more than one run: {seen:?}");
    assert!(seen.windows(2).all(|w| w[0].0 < w[1].0), "rising: {seen:?}");
    assert!(seen.iter().all(|&(_, t)| t == file.len() as u64));
    assert_eq!(seen.last().map(|s| s.0), Some(file.len() as u64));
}
