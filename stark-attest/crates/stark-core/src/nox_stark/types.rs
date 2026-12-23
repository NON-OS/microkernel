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

//! A NOX STARK proof. The query positions are not in it: both sides draw them
//! from the transcript, and FRI and the openings below answer the same ones.

use crate::field::{Fp, Fp4};
use crate::fri_nox::NoxFriProof;
use alloc::vec::Vec;

/// The trace row and the composition row at one position, with their paths.
/// `comp` holds the four base coordinates of each composition column in turn.
#[derive(Clone, Debug, PartialEq)]
pub struct NoxQuery {
    pub trace: Vec<Fp>,
    pub trace_path: Vec<[u8; 32]>,
    pub comp: Vec<Fp>,
    pub comp_path: Vec<[u8; 32]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NoxStarkProof {
    pub trace_root: [u8; 32],
    pub comp_root: [u8; 32],
    /// Every trace column at `z * g^k` for each row `k` of the window, row by row.
    pub ood_frame: Vec<Fp4>,
    /// Each composition column at `z`.
    pub comp_ood: Vec<Fp4>,
    pub fri: NoxFriProof,
    pub queries: Vec<NoxQuery>,
}
