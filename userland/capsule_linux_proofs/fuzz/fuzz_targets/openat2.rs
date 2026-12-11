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

//! the checks of openat2 as they ship (file/calls/openat2), on a struct
//! open_how, a link table, a working directory, a directory descriptor and
//! a name, all from the input. struct open_how is answered exactly as
//! Linux answers it (how_linux.rs), and the flags of openat as Linux takes them;
//! any later refusal is one the walk documents. A name allowed under
//! RESOLVE_BENEATH resolves inside the directory and never steps out of it
//! once in; under RESOLVE_IN_ROOT it ends inside the root; NO_SYMLINKS
//! allows no link, NO_XDEV no other mount.
//! The checks live in the crate (openat2/fuzz_one.rs), so the inputs that
//! once ran for seconds replay there as tests.
#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::linux::file::calls::openat2::fuzz_one::one;

fuzz_target!(|data: &[u8]| one(data));
