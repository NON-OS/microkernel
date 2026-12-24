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

//! The check on the set built into this kernel, timed by the uptime clock
//! (timed.rs); a release kernel then judges the signed root (release.rs).

use super::record::Taken;
use super::rule::Verdict;
use super::set::{AGGREGATE, MANIFESTS, ROOT};

pub(super) fn run() -> (Verdict, Taken) {
    let mut clock = crate::sys::timer::uptime::uptime_us;
    let (verdict, taken) = super::timed::run_with(MANIFESTS, AGGREGATE, ROOT, &mut clock);
    #[cfg(feature = "nonos-release")]
    let verdict = super::release::judge(verdict, MANIFESTS, ROOT);
    (verdict, taken)
}
