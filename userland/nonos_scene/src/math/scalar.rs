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

pub fn max(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}

pub fn min(a: f32, b: f32) -> f32 {
    if a < b {
        a
    } else {
        b
    }
}

pub fn clamp01(a: f32) -> f32 {
    min(1.0, max(0.0, a))
}

pub fn abs(a: f32) -> f32 {
    if a < 0.0 {
        -a
    } else {
        a
    }
}

/// Move toward `target` by the fraction `k`, and land on it once within
/// 1/256: an exponential approach never arrives on its own, and a level
/// that keeps creeping keeps repainting cells for nothing.
pub fn settle(now: f32, target: f32, k: f32) -> f32 {
    let next = now + (target - now) * k;
    if abs(target - next) < 1.0 / 256.0 {
        target
    } else {
        next
    }
}
