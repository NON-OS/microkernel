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

//! The attribute table as it ships: setxattr's flags, CREATE and REPLACE
//! each as Linux answers them and both at once refused, whether the name is
//! set or not, with nothing kept. The table is one static, so its checks run
//! in one test, one after another.

use super::xattr_table::{get, set};

const CREATE: u64 = 1;
const REPLACE: u64 = 2;
const EINVAL: i64 = 22;

#[test]
fn the_attribute_table() {
    flags();
}

fn flags() {
    let (path, name) = (&b"/tmp/both-flags"[..], &b"user.both"[..]);
    assert_eq!(set(path, name, vec![1], CREATE | REPLACE), Err(EINVAL), "a name not set");
    assert_eq!(get(path, name), Err(61), "nothing kept");
    assert_eq!(set(path, name, vec![2], 0), Ok(()));
    assert_eq!(set(path, name, vec![3], CREATE | REPLACE), Err(EINVAL), "a name set");
    assert_eq!(get(path, name), Ok(vec![2]), "the value as it was");

    // Each alone, as Linux answers it.
    let (path, name) = (&b"/tmp/one-flag"[..], &b"user.one"[..]);
    assert_eq!(set(path, name, vec![1], REPLACE), Err(61));
    assert_eq!(set(path, name, vec![1], CREATE), Ok(()));
    assert_eq!(set(path, name, vec![2], CREATE), Err(17));
    assert_eq!(set(path, name, vec![3], REPLACE), Ok(()));
    assert_eq!(get(path, name), Ok(vec![3]));
}
