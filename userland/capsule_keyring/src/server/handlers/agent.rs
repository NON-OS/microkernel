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
//! The allowance ops (nonos_allowance::wire). The dispatcher has already
//! held the sender to the names that may ask each op; here the pid in each
//! body must be that of the sender, as for every other op.
//!
//! An agent pays only by SPEND, and SPEND signs only a NOX transfer, on a
//! chain the wallet offers, that the allowance of the agent covers: the chain it
//! names, a most-it-could-pay fee (gas times max fee per gas) within its
//! ceiling, a recipient it names and an amount within what is left of its
//! limit. It is signed
//! with the key the owner named, as the owner, and only then counted. Every
//! SPEND refused for what it asked to pay is kept in the refusal log, which
//! the owner and the forge can read.

use alloc::vec::Vec;

use nonos_allowance::wire::{
    caller, parse_allow, parse_refused, parse_revoke, parse_spend, put_refused, status, E_ACCES,
    E_INVAL, OK, OP_ALLOW, OP_REFUSED, OP_REVOKE, OP_SPEND,
};
use nonos_allowance::{erc20, Ask, Refusal};
use nonos_libc::mk_uptime_ms;
use nonos_nox_config::{address, Contract};

use super::sign_tx::sign_frame;
use super::sign_tx_parse::parse;
use crate::allowance::Agents;
use crate::protocol::{encode_response, Request};
use crate::store::Store;

pub fn agent(agents: &mut Agents, store: &mut Store, req: Request<'_>, sender: u32) -> Vec<u8> {
    let Some((pid, body)) = caller(req.payload) else {
        return encode_response(req.seq, E_INVAL, &[]);
    };
    if crate::server::resolve_caller(pid, sender).is_none() {
        return encode_response(req.seq, E_ACCES, &[]);
    }
    let answer = match req.op {
        OP_ALLOW => parse_allow(body, sender, now())
            .ok_or(E_INVAL)
            .and_then(|a| agents.table.allow(a, now()).map(|_| Vec::new()).map_err(status)),
        OP_REVOKE => parse_revoke(body)
            .ok_or(E_INVAL)
            .and_then(|a| agents.table.revoke(&a, sender).map(|_| Vec::new()).map_err(status)),
        OP_SPEND => spend(agents, store, body),
        OP_REFUSED => parse_refused(body).ok_or(E_INVAL).map(|from| put_refused(&agents.log, from)),
        _ => Err(E_INVAL),
    };
    match answer {
        Ok(body) => encode_response(req.seq, OK, &body),
        Err(code) => encode_response(req.seq, code, &[]),
    }
}

fn spend(agents: &mut Agents, store: &mut Store, body: &[u8]) -> Result<Vec<u8>, i32> {
    let (agent, tail) = parse_spend(body).ok_or(E_INVAL)?;
    // Read first as those of no one, to know what it would pay before whose it is.
    let frame = |pid: u32, key: u32| [&pid.to_le_bytes()[..], &key.to_le_bytes(), tail].concat();
    let unowned = frame(0, 0);
    let tx = parse(&unowned).ok_or(E_INVAL)?;
    let token = address(u64::from_be_bytes(tx.chain_be), Contract::NoxToken).ok();
    let Some((recipient, amount)) = erc20::payment(&tx.to, &tx.value, tx.data, token) else {
        agents.log.record(agent, [0; 20], 0, Refusal::NotTransfer);
        return Err(status(Refusal::NotTransfer));
    };
    let fees = (&tx.gas, &tx.max_fee, &tx.max_priority);
    let ask = Ask::of_tx((recipient, amount), tx.chain_be, fees);
    let (owner, key) = match agents.table.check(&agent, &ask, now()) {
        Ok(a) => (a.owner_pid, a.key),
        Err(why) => {
            agents.log.record(agent, recipient, amount, why);
            return Err(status(why));
        }
    };
    let signed = sign_frame(store, &frame(owner, key), owner)?;
    agents.table.charge(&agent, &ask);
    Ok(signed)
}

/// The uptime of the keyring in ms. An uptime the kernel could not give reads as
/// the end of time, when every allowance has expired: nothing is paid.
fn now() -> u64 {
    u64::try_from(mk_uptime_ms()).unwrap_or(u64::MAX)
}
