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

//! The check itself, timed, with no kernel state: measure every manifest the
//! kernel carries, ask the aggregate for its table, judge the two (rule.rs).
//! run.rs gives it the built-in set and the uptime clock; the enroll tool's
//! tests give it their own set and a counting clock.

use super::check::{measure_manifests, table, BITS};
use super::record::Taken;
use super::rule::{judge, Verdict};

/// The verdict on `aggregate` under `root` against `manifests`, and the
/// microseconds each step took by `clock`.
pub fn run_with(
    manifests: &[&[u8]],
    aggregate: Option<&[u8]>,
    root: Option<[u8; 32]>,
    clock: &mut dyn FnMut() -> u64,
) -> (Verdict, Taken) {
    let mut taken = Taken {
        measured: manifests.len().min(usize::from(u16::MAX)) as u16,
        bits: BITS,
        ..Taken::default()
    };
    let Some(blob) = aggregate else {
        return (judge(false, None, &[]), taken);
    };
    let t0 = clock();
    let measured = measure_manifests(manifests);
    let t1 = clock();
    let proved = root.and_then(|root| table(blob, &root));
    let t2 = clock();
    taken.measure_us = t1.saturating_sub(t0).min(u64::from(u32::MAX)) as u32;
    taken.verify_us = t2.saturating_sub(t1).min(u64::from(u32::MAX)) as u32;
    (judge(true, proved.as_deref(), &measured), taken)
}
