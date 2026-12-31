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

//! What a build in a box starts with (env.rs): go keeps its work in the
//! home, which a toolchain image sizes for it (declared::build_home), not
//! in the 16 MiB scratch, and cargo keeps no incremental state, whose names
//! a first build pays for with nothing to reuse. Both are the first
//! first program environment alone, so a setting of the person replaces them.

use crate::linux::env::{default, with_pwd};

fn values<'a>(env: &'a [Vec<u8>], key: &[u8]) -> Vec<&'a [u8]> {
    env.iter().filter_map(|v| v.strip_prefix(key)).collect()
}

#[test]
fn go_keeps_its_work_in_the_home() {
    for env in [default(), with_pwd(b"/root/hi", false), with_pwd(b"/", true)] {
        let home = values(&env, b"HOME=");
        assert_eq!(values(&env, b"GOTMPDIR="), home, "once, and the home itself");
        assert_eq!(home, [&b"/root"[..]]);
    }
}

#[test]
fn cargo_keeps_no_incremental_state() {
    for env in [default(), with_pwd(b"/root", false)] {
        assert_eq!(values(&env, b"CARGO_INCREMENTAL="), [&b"0"[..]]);
    }
}
