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

//! Any bytes as a window of user pages and the user object calls, MkDataFeed,
//! the crypto vector readers, the artifact copies of MkProcSpawn and
//! local_image's copy and digest on ranges near it (check/data.rs of
//! usercopy_proofs): each answer is the one the call's words, the policy and
//! the page states give, a put or a feed keeps exactly the caller's bytes, a
//! read writes exactly what it answers, and a refused call moves no byte.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| usercopy_proofs::check::data_calls(data));
