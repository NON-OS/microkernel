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

//! The domains of a NOX STARK. The trace has `t` rows; the composition is
//! evaluated on a coset of `split * t` points, enough for its degree; every
//! commitment and FRI live on the `n = 2^LOG_BLOWUP * t` points
//! `shift * omega^j`, walked as `2^LOG_BLOWUP` cosets of the trace subgroup.

use crate::air::Air;
use crate::field::Fp;
use crate::fri::root_of_unity;
use crate::nox_params::{LOG_BLOWUP, MAX_LOG_DOMAIN};

/// The coset shift of every NONOS STARK domain.
pub const SHIFT: u64 = 7;

pub struct Geometry {
    pub log_t: u32,
    pub t: usize,
    pub log_n: u32,
    pub n: usize,
    /// Composition columns, the constraint degree rounded up to a power of two.
    pub split: usize,
    pub width: usize,
    pub window: usize,
    pub blowup: usize,
    pub g: Fp,
    pub omega: Fp,
    pub shift: Fp,
}

impl Geometry {
    /// The geometry of `air`, or `None` when it does not fit the profile: an
    /// empty trace, a domain past `MAX_LOG_DOMAIN`, or a degree past the blowup.
    pub fn of<A: Air>(air: &A) -> Option<Geometry> {
        let log_t = air.log_trace_len();
        let split = air.constraint_degree().max(1).checked_next_power_of_two()?;
        let log_n = log_t.checked_add(LOG_BLOWUP)?;
        let window = air.window_size();
        if log_t == 0 || log_n > MAX_LOG_DOMAIN || split > 1 << LOG_BLOWUP || window == 0 {
            return None;
        }
        Some(Geometry {
            log_t,
            t: 1 << log_t,
            log_n,
            n: 1 << log_n,
            split,
            width: air.trace_width(),
            window,
            blowup: 1 << LOG_BLOWUP,
            g: root_of_unity(log_t),
            omega: root_of_unity(log_n),
            shift: Fp::from_u64(SHIFT),
        })
    }

    /// The point at position `j`: `shift * omega^j`.
    pub fn point(&self, j: usize) -> Fp {
        self.shift * self.omega.pow(j as u64)
    }

    /// The first point of coset `c`; its row `i` is position `c + blowup * i`.
    pub fn coset_shift(&self, c: usize) -> Fp {
        self.point(c)
    }
}
