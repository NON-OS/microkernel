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

//! The noxVersion() check of the final token on synthetic answers: only
//! the exact ABI string "NONOS_NOX_FINAL" matches.

use nonos_nox_config::*;

fn version(s: &str) -> Vec<u8> {
    let mut out = vec![0u8; 64];
    out[31] = 32;
    out[63] = s.len() as u8;
    out.extend_from_slice(s.as_bytes());
    out.resize(64 + s.len().div_ceil(32) * 32, 0);
    out
}

#[test]
fn only_the_exact_final_version_string_matches() {
    assert!(nox_version_matches(&version("NONOS_NOX_FINAL")));
    assert!(!nox_version_matches(&version("NONOS_NOX_MAINNET_V3_1")));
    assert!(!nox_version_matches(&version("NONOS_NOX_FINAL2")));
    assert!(!nox_version_matches(&version("NONOS_NOX_FINA")));
    assert!(!nox_version_matches(&[]));
    let mut extra = version("NONOS_NOX_FINAL");
    extra.extend_from_slice(&[0; 32]);
    assert!(!nox_version_matches(&extra), "a trailing word");
    let mut dirty = version("NONOS_NOX_FINAL");
    *dirty.last_mut().unwrap() = 1;
    assert!(!nox_version_matches(&dirty), "dirty padding");
    let mut moved = version("NONOS_NOX_FINAL");
    moved[31] = 64;
    assert!(!nox_version_matches(&moved), "another offset");
    let short = version("NONOS_NOX_FINAL");
    assert!(!nox_version_matches(&short[..95]), "cut short");
}
