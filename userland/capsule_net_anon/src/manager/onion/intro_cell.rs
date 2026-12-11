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

//! INTRODUCE1, built for the chosen introduction point and sent through
//! its open circuit (hs_circuit.c on the client side).

use crate::crypto::Ephemeral;
use crate::onion::cells::{introduce1, link_specifiers, RELAY_INTRODUCE1};
use crate::onion::hs_ntor::intro_keys;
use crate::onion::pow::extension;
use crate::trace;

use super::super::out::send_relay;
use super::super::state::Manager;
use super::introduce::give_up_intro;
use super::job::{OnionJob, PowState};

/// INTRODUCE1 through the open introduction circuit. The ephemeral key is
/// kept: RENDEZVOUS2 is finished with it.
pub(super) fn send_introduce(
    state: &mut Manager,
    job: &mut OnionJob,
    circuit: u32,
    now: u64,
) -> Result<(), u8> {
    let (Some(point), Some(rp)) = (job.introduced.clone(), job.rendezvous_point.clone()) else {
        return give_up_intro(state, job, now);
    };
    let Ok(ephemeral) = Ephemeral::generate() else {
        return give_up_intro(state, job, now);
    };
    let Ok(dh_bx) = ephemeral.shared(&point.enc_key) else {
        return give_up_intro(state, job, now);
    };
    let keys = intro_keys(
        &dh_bx,
        &point.auth_key,
        &ephemeral.public,
        &point.enc_key,
        &job.lookup.subcredential,
    );
    let specs = link_specifiers(rp.address, rp.or_port, &rp.rsa_identity, &rp.ed25519_identity);
    let field = match &job.pow_state {
        PowState::Solved(solution) => Some(extension(solution)),
        _ => None,
    };
    let Some(cell) = introduce1(
        &point.auth_key,
        &ephemeral.public,
        &keys,
        &job.cookie,
        (&rp.ntor_onion_key, &specs),
        field.as_ref(),
    ) else {
        return give_up_intro(state, job, now);
    };
    let Some(index) = state.circuits.iter().position(|c| c.id == circuit) else {
        return give_up_intro(state, job, now);
    };
    if send_relay(state, index, RELAY_INTRODUCE1, 0, &cell).is_err() {
        return give_up_intro(state, job, now);
    }
    job.ephemeral = Some(ephemeral);
    job.sent = true;
    /* The nonce is spent; the next introduction solves afresh. */
    job.pow_state = PowState::Idle;
    trace::say_num(b"onion introduce sent", circuit as u64);
    Ok(())
}
