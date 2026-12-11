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

//! `BigUint` multiplication: schoolbook `Mul` over 64-bit limbs with
//! 128-bit products, and `square`.

extern crate alloc;

use super::super::BigUint;
use alloc::vec;
use core::ops::Mul;

impl Mul<&BigUint> for &BigUint {
    type Output = BigUint;

    fn mul(self, other: &BigUint) -> BigUint {
        if self.is_zero() || other.is_zero() {
            return BigUint::zero();
        }

        let result_len = self.limbs.len() + other.limbs.len();
        let mut result = vec![0u64; result_len];

        for i in 0..self.limbs.len() {
            let mut carry = 0u128;

            for j in 0..other.limbs.len() {
                let product = (self.limbs[i] as u128) * (other.limbs[j] as u128)
                    + (result[i + j] as u128)
                    + carry;
                result[i + j] = product as u64;
                carry = product >> 64;
            }

            let mut k = i + other.limbs.len();
            while carry != 0 {
                let sum = (result[k] as u128) + carry;
                result[k] = sum as u64;
                carry = sum >> 64;
                k += 1;
            }
        }

        BigUint::normalize(result)
    }
}

impl Mul<BigUint> for BigUint {
    type Output = BigUint;
    fn mul(self, other: BigUint) -> BigUint {
        &self * &other
    }
}

impl Mul<&BigUint> for BigUint {
    type Output = BigUint;
    fn mul(self, other: &BigUint) -> BigUint {
        &self * other
    }
}

impl Mul<BigUint> for &BigUint {
    type Output = BigUint;
    fn mul(self, other: BigUint) -> BigUint {
        self * &other
    }
}

impl BigUint {
    pub fn square(&self) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        if self.is_one() {
            return Self::one();
        }

        self * self
    }
}
