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

//! NTRU polynomials: the `Polynomial` type, ring operations, inverses
//! mod 3 and q, ternary sampling and the shared-secret hash.

mod hash;
mod inverse;
mod ops;
mod sample;
mod types;

pub(super) use hash::hash_to_shared_secret;
pub(super) use inverse::{poly_inverse_mod_3, poly_inverse_mod_q};
pub(super) use sample::sample_ternary;
pub(super) use types::Polynomial;
