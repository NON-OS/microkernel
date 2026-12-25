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
//! Any bytes as a window of user pages, a capsule's answer and the crypto
//! calls of src/syscall/dispatch/crypto as they ship (check/crypto.rs of
//! usercopy_proofs): each answer is the one the call's checks, the policy,
//! the page states and the capsule give, a call that answers writes
//! exactly the capsule's bytes, and a refused one writes no byte.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| usercopy_proofs::check::crypto_calls(data));
