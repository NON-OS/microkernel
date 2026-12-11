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

//! Verify a proof against the statement, wire parameters and circuit shape.

use alloc::string::ToString;
use stark_proofs::crypto::stark::air::{
    periodic_root, stark_verify_ext_rounds_why, StarkProofExtRounds,
};
use stark_proofs::proof_wire::{deserialize_rounds, ParamSet};

use crate::circuit::build;
use crate::params::{EXTRA_BLOWUP_BITS, GRIND_BITS, N_QUERIES};
use crate::statement::Statement;

use super::{Error, Proof};

/// The parameters a proof of `st` must carry in its header.
fn params_of(st: &Statement) -> Result<ParamSet, Error> {
    let shape = build(st, None).ok_or(Error::Shape)?.wired;
    Ok(ParamSet::of(&shape, N_QUERIES, GRIND_BITS, EXTRA_BLOWUP_BITS))
}

pub(super) fn verify_rounds(st: &Statement, rounds: &StarkProofExtRounds) -> Result<(), Error> {
    let shape = build(st, None).ok_or(Error::Shape)?.wired;
    let root = periodic_root(&shape, EXTRA_BLOWUP_BITS);
    stark_verify_ext_rounds_why(
        shape,
        rounds,
        N_QUERIES,
        GRIND_BITS,
        EXTRA_BLOWUP_BITS,
        &root,
        &st.publics(),
    )
    .map_err(|why| Error::NotVerified(why.to_string()))
}

/// Verify proof bytes against the statement alone. The header must name
/// this circuit at shape A, so a proof at a weaker point is refused before it
/// is read. The periodic root is recomputed from the shape, never taken from
/// the prover.
pub fn verify(st: &Statement, proof: &Proof) -> Result<(), Error> {
    let params = params_of(st)?;
    let rounds = deserialize_rounds(&proof.bytes, &params)
        .ok_or_else(|| Error::NotVerified("not a proof of this circuit at shape A".to_string()))?;
    verify_rounds(st, &rounds)
}
