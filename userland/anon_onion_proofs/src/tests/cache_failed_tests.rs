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

//! The descriptor cache keeps nothing from a lookup that failed.

use super::world::{net, Faults};

/* A lookup that fails leaves nothing in the cache: the next one asks the
 * HSDirs again. */
#[test]
fn a_failed_lookup_caches_nothing() {
    let mut n = net(Faults { bad_signature: true, ..Faults::default() }, |_| {});
    let first = n.open(n.address().as_bytes(), 80).unwrap();
    n.run(80);
    assert_eq!(n.stream(first).0, "ended 2");
    let asked = n.world.hsdirs_asked.len();
    let second = n.open(n.address().as_bytes(), 80).unwrap();
    n.run(80);
    assert_eq!(n.stream(second).0, "ended 2");
    assert!(n.world.hsdirs_asked.len() > asked);
}
