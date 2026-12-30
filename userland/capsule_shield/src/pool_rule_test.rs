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

//! The prover leaves a core to the desktop and always has a worker.

use super::workers_for;

#[test]
fn every_core_but_one_proves() {
    assert_eq!(workers_for(4), 3);
    assert_eq!(workers_for(2), 1);
    assert_eq!(workers_for(64), 63);
}

#[test]
fn one_core_or_none_reported_still_proves_on_one() {
    assert_eq!(workers_for(1), 1);
    assert_eq!(workers_for(0), 1);
}

#[test]
fn never_every_core_and_never_none() {
    for cores in 2..=512 {
        let w = workers_for(cores);
        assert!(w >= 1 && w < cores, "{cores} cores, {w} workers");
    }
}
