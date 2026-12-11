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

//! The package hash a card names its release by, and asks the reviews of
//! that release with, is the one the market writes, after the manifest
//! hash; a release answer cut anywhere names no package.

use nonos_market_proto::parse_release;

use crate::readiness_tests::fixture::release;
use crate::release_wire::encode;

#[test]
fn the_package_read_is_the_package_written() {
    let mut rel = release("x86_64-linux", 0);
    (rel.manifest_hash, rel.package_hash) = ([0x11; 32], [0x3C; 32]);
    let body = encode(&rel);
    assert_eq!(parse_release(&body).map(|r| r.package), Some([0x3C; 32]));
    for n in 0..body.len() {
        assert!(parse_release(&body[..n]).is_none(), "cut at {n}");
    }
}
