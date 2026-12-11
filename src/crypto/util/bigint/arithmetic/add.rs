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

//! `BigUint` addition: the `Add` operator impls with limb carry
//! propagation.

extern crate alloc;

use super::super::BigUint;
use alloc::vec::Vec;
use core::ops::Add;

impl Add<&BigUint> for &BigUint {
    type Output = BigUint;

    fn add(self, other: &BigUint) -> BigUint {
        let max_len = core::cmp::max(self.limbs.len(), other.limbs.len());
        let mut result = Vec::with_capacity(max_len + 1);
        let mut carry = 0u64;

        for i in 0..max_len {
            let a = self.limbs.get(i).copied().unwrap_or(0);
            let b = other.limbs.get(i).copied().unwrap_or(0);

            let sum = (a as u128) + (b as u128) + (carry as u128);
            result.push(sum as u64);
            carry = (sum >> 64) as u64;
        }

        if carry != 0 {
            result.push(carry);
        }

        BigUint { limbs: result }
    }
}

impl Add<BigUint> for BigUint {
    type Output = BigUint;
    fn add(self, other: BigUint) -> BigUint {
        &self + &other
    }
}

impl Add<&BigUint> for BigUint {
    type Output = BigUint;
    fn add(self, other: &BigUint) -> BigUint {
        &self + other
    }
}

impl Add<BigUint> for &BigUint {
    type Output = BigUint;
    fn add(self, other: BigUint) -> BigUint {
        self + &other
    }
}

impl BigUint {}
