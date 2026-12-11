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
//! The fitted models the gate measures (B7), one row each: a fit of a
//! model set tier, made by `tide-fit <file> <budget_mib> 8 16` on the bench
//! host (tide_bench), named by the SHA-256 and length of the
//! `tide-fitted-<digest>` file it writes. The file is laid on the data
//! volume under that name and the engine imports it by digest and length.
//! A fit is exact: the model with it gives the tokens of the full model.

use crate::catalogue::hex32;

pub struct Fit {
    /// The model set tier the fit is of.
    pub tier: &'static str,
    /// The memory its kept experts were fitted to.
    pub budget_mib: u64,
    /// The fitted file length and SHA-256, lower-case hex.
    pub bytes: u64,
    pub sha256: &'static str,
}

impl Fit {
    /// The bytes of the digest; None if the text is not 64 lower-case hex digits.
    pub fn digest(&self) -> Option<[u8; 32]> {
        hex32(self.sha256)
    }
}

/// The fits pinned so far. A row is added when tide-fit has run on the
/// pinned file of its tier, with the digest and length it printed.
pub static FITS: &[Fit] = &[Fit {
    tier: "qwen3-30b-a3b",
    budget_mib: 4096,
    bytes: 814,
    sha256: "7c3f03134d09d364e4acd6dd217791df50578e85e14b3ed610af7922979afe34",
}];
