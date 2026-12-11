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

//! The three steps of a Keccak-f[1600] round before iota, each over index
//! loops: theta, rho with pi, and chi.

use super::constants::{PI_LANE, RHO_OFFSETS};

pub(super) fn theta(state: &mut [u64; 25]) {
    let mut c = [0u64; 5];
    let mut x = 0;
    while x < 5 {
        c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        x += 1;
    }
    let mut i = 0;
    while i < 25 {
        let x = i % 5;
        state[i] ^= c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
        i += 1;
    }
}

pub(super) fn rho_pi(state: &mut [u64; 25]) {
    let mut current = state[1];
    let mut i = 0;
    while i < 24 {
        current = rho_pi_step(state, i, current);
        i += 1;
    }
}

/// Lane `PI_LANE[i]` takes `current` rotated, and its old value goes on.
fn rho_pi_step(state: &mut [u64; 25], i: usize, current: u64) -> u64 {
    let j = PI_LANE[i];
    let temp = state[j];
    state[j] = current.rotate_left(RHO_OFFSETS[i]);
    temp
}

pub(super) fn chi(state: &mut [u64; 25]) {
    let t = *state;
    let mut i = 0;
    while i < 25 {
        let y = i / 5 * 5;
        let x = i % 5;
        state[i] = t[i] ^ ((!t[y + (x + 1) % 5]) & t[y + (x + 2) % 5]);
        i += 1;
    }
}
