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

//! `Scalar::invert` for P-384: raises to n-2 by Fermat with
//! constant-time selection, returning `None` for zero.

use super::types::Scalar;

impl Scalar {
    /// Modular inverse via Fermat little theorem: s^(n-2) mod n
    pub fn invert(&self) -> Option<Self> {
        let n_minus_2: [u64; 6] = [
            0xECEC196ACCC52971,
            0x581A0DB248B0A77A,
            0xC7634D81F4372DDF,
            0xFFFFFFFFFFFFFFFF,
            0xFFFFFFFFFFFFFFFF,
            0xFFFFFFFFFFFFFFFF,
        ];

        let mut result = Self::ONE;
        let mut base = self.clone();

        for &limb in n_minus_2.iter() {
            for bit in 0..64 {
                let mul_result = result.mul(&base);
                let mask = 0u64.wrapping_sub((limb >> bit) & 1);
                result = Self::ct_select(mask, &mul_result, &result);
                base = base.mul(&base);
            }
        }

        let is_zero = self.ct_is_zero();
        if is_zero == 1 {
            None
        } else {
            Some(result)
        }
    }
}
