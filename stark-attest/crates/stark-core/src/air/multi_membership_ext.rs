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

//! The extension-field face of `MultiMembership`. Both evaluations are the one
//! generic transition, so the base form is the same polynomial and the prover
//! may compose in the base field (`AirExt::transition_base`), and the NOX
//! engine checks the same polynomial over `Fp4`.

use super::super::super::field::{Fp, Fp2, Fp4};
use super::super::super::nox_stark::NoxAir;
use super::super::spec::AirExt;
use super::MultiMembership;
use alloc::vec::Vec;

impl AirExt for MultiMembership {
    fn transition_ext(&self, window: &[Fp2], periodic: &[Fp2]) -> Vec<Fp2> {
        self.transition_gen(window, periodic)
    }

    fn transition_base(&self, window: &[Fp], periodic: &[Fp]) -> Option<Vec<Fp>> {
        Some(self.transition_gen(window, periodic))
    }
}

impl NoxAir for MultiMembership {
    fn transition_fp(&self, window: &[Fp], periodic: &[Fp]) -> Vec<Fp> {
        self.transition_gen(window, periodic)
    }

    fn transition_fp4(&self, window: &[Fp4], periodic: &[Fp4]) -> Vec<Fp4> {
        self.transition_gen(window, periodic)
    }
}
