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

use super::error::MemEncryptionError;
use super::tme::{enable_tme, init_tme};
use super::types::EncryptionCapability;

#[test]
fn a_part_without_tme_is_refused_before_any_msr() {
    let cap = EncryptionCapability::none();
    assert!(!cap.tme_supported);
    assert!(matches!(init_tme(&cap), Err(MemEncryptionError::NotSupported)));
    assert!(matches!(enable_tme(&cap), Err(MemEncryptionError::NotSupported)));
}
