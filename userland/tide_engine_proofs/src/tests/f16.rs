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
//! The software f16 conversion is exact one way and rounds to nearest, ties
//! to even, the other, over every half there is.

use tide_engine::quant::{f16_to_f32, f32_to_f16};

#[test]
fn every_half_widens_to_its_value() {
    for h in 0..=u16::MAX {
        let (sign, exp, man) = (h >> 15, (h >> 10) & 0x1f, (h & 0x3ff) as f64);
        let magnitude = match exp {
            0 => man * 2f64.powi(-24),
            0x1f => continue,
            e => (1.0 + man / 1024.0) * 2f64.powi(e as i32 - 15),
        };
        let want = if sign == 1 { -magnitude } else { magnitude };
        assert_eq!(f16_to_f32(h) as f64, want, "half {h:#06x}");
    }
    assert!(f16_to_f32(0x7e00).is_nan());
    assert_eq!(f16_to_f32(0x7c00), f32::INFINITY);
}

#[test]
fn narrowing_rounds_to_nearest_even() {
    for h in 0..0x7bffu16 {
        let (a, b) = (f16_to_f32(h), f16_to_f32(h + 1));
        assert_eq!(f32_to_f16(a), h);
        let mid = (a + b) / 2.0;
        let even = if h % 2 == 0 { h } else { h + 1 };
        assert_eq!(f32_to_f16(mid), even, "the tie between {h:#06x} and the next");
        assert_eq!(f32_to_f16(f32::from_bits(mid.to_bits() - 1)), h);
        assert_eq!(f32_to_f16(f32::from_bits(mid.to_bits() + 1)), h + 1);
        assert_eq!(f32_to_f16(-mid), even | 0x8000);
    }
    assert_eq!(f32_to_f16(65520.0), 0x7c00, "past the largest half");
    assert_eq!(f32_to_f16(1e-9), 0);
}
