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
//! A release Terminal holds neither LocalSign nor ProcessSpawn (only a
//! development seal grants them): `nonos dev build` keeps nothing and says
//! so, and `nonos dev run` is refused and says so. Nothing else changes.

use nonos_dev::{judge, run_refused, NotKept, NO_LOCAL_SIGN};

#[test]
fn a_release_terminal_neither_tags_nor_starts_and_says_why() {
    let mut refused = |_: u64| -> Result<Vec<u8>, i64> { Err(NO_LOCAL_SIGN) };
    let kept = judge(0, b"\x7fELF", &mut refused, 0x59, 0x59);
    assert_eq!(kept, Err(NotKept::NotTagged(NO_LOCAL_SIGN)));
    assert!(NotKept::NotTagged(NO_LOCAL_SIGN).says("hello").contains("holds no LocalSign"));
    assert!(run_refused("hello", -1).contains("holds no ProcessSpawn"));
    assert!(run_refused("hello", -13).contains("run nonos dev build hello"));
}
