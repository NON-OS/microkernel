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

//! A guest is given no protection keys: pkey_alloc refuses its arguments as
//! Linux does and then answers ENOSPC, pkey_free has nothing to free, and
//! pkey_mprotect is mprotect for key -1 alone.

use super::pkey::{pkey_alloc, pkey_free, pkey_refusal};

const EINVAL: u64 = -22i64 as u64;
const ENOSPC: u64 = -28i64 as u64;

#[test]
fn no_key_is_ever_free() {
    assert_eq!(pkey_alloc(0, 0), ENOSPC);
    assert_eq!(pkey_alloc(0, 1), ENOSPC, "PKEY_DISABLE_ACCESS");
    assert_eq!(pkey_alloc(0, 3), ENOSPC);
}

#[test]
fn bad_arguments_are_refused_before_the_keys_are_counted() {
    assert_eq!(pkey_alloc(1, 0), EINVAL, "flags");
    assert_eq!(pkey_alloc(0, 4), EINVAL, "an unknown right");
}

#[test]
fn no_key_can_be_freed() {
    for key in [0, 1, 15, u64::MAX] {
        assert_eq!(pkey_free(key), EINVAL);
    }
}

#[test]
fn only_key_minus_one_is_plain_mprotect() {
    assert_eq!(pkey_refusal(u64::MAX), None);
    assert_eq!(pkey_refusal(0xFFFF_FFFF), None, "an int, read as one");
    assert_eq!(pkey_refusal(0), Some(EINVAL));
    assert_eq!(pkey_refusal(1), Some(EINVAL));
}
