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
//! A tag MkLocalSign mints names nothing beyond the local-build ceiling
//! (src/security/local_build/sign.rs).

use super::{at, body};

const SIGN: &str = include_str!("../../../../../src/security/local_build/sign.rs");

#[test]
fn a_tag_names_nothing_beyond_the_local_ceiling() {
    let sign = body(SIGN, "pub fn sign(");
    assert!(sign.contains("if granted_caps & !super::rules::LOCAL_CEILING != 0 {"));
    assert!(
        at(sign, "LOCAL_CEILING") < at(sign, "context(digest, granted_caps)"),
        "checked before minting"
    );
}
