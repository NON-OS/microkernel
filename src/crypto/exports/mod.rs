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

//! The flat export surface of the crypto crate: asymmetric, core, hash,
//! post-quantum and symmetric re-exports.

pub mod asym_exports;
pub mod core_exports;
pub mod hash_exports;
pub mod pqc_exports;
pub mod sym_exports;

pub use asym_exports::*;
pub use core_exports::*;
pub use hash_exports::*;
// Every post-quantum export is behind a build feature; with none on there
// is nothing to re-export.
#[cfg(any(
    feature = "mlkem512",
    feature = "mlkem768",
    feature = "mlkem1024",
    feature = "mldsa2",
    feature = "mldsa3",
    feature = "mldsa5",
    feature = "pqc-unvetted"
))]
pub use pqc_exports::*;
pub use sym_exports::*;
