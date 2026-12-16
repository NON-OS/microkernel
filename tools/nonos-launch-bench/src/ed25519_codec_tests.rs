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

//! The field and point codecs of the kernel Ed25519 the bench verifies with.

use crate::crypto::asymmetric::ed25519::{fe_frombytes, fe_tobytes, ge_unpack};

#[test]
fn the_base_point_unpacks_and_its_y_round_trips() {
    let mut base = [0x66u8; 32];
    base[0] = 0x58;
    assert!(ge_unpack(&base).is_some());
    assert_eq!(fe_tobytes(&fe_frombytes(&base)), base);
}
