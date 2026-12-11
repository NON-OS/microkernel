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

//! `BigUint`: arbitrary-precision unsigned integers over 64-bit limbs,
//! with arithmetic, bit operations, conversions, division, modular
//! arithmetic and primality testing.

mod arithmetic;
mod bitops;
mod constructors;
mod conversion;
mod division;
mod from_hex;
mod modular;
mod primality;
mod query;
mod types;

pub use types::{BigUint, LIMB_BITS};
