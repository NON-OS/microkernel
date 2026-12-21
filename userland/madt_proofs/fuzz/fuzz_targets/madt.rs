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

//! Any bytes as an MADT: the shipped parser reads them without a panic,
//! records each processor once, and every record holds to what its structure
//! can say (`check::madt`).

#![no_main]

use libfuzzer_sys::fuzz_target;
use madt_proofs::check::madt;

fuzz_target!(|data: &[u8]| {
    madt(data);
});
