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

use alloc::vec::Vec;

use super::handlers;
use crate::protocol::{
    encode_response, Request, EACCES, EINVAL, OP_BACKUP_CHECK, OP_BACKUP_OPEN, OP_BACKUP_POLL,
    OP_BACKUP_SEAL, OP_BACKUP_TAKE, OP_COUNT, OP_DELETE, OP_HISTORY_KEY, OP_LIST,
    OP_LIST_WALLET_RAILS, OP_LOCK, OP_METADATA, OP_RETRIEVE, OP_SHIELD_MATERIAL, OP_SHIELD_OPEN,
    OP_SHIELD_SEAL, OP_SIGN_NOX_STAKE, OP_SIGN_NOX_STAKE_APPROVE, OP_SIGN_NOX_STAKE_LOCKED,
    OP_SIGN_NOX_UNSTAKE, OP_SIGN_TX, OP_SIGN_TYPED_DATA, OP_STORE, OP_UNLOCK, OP_VAULT_OPEN,
    OP_VAULT_SEAL, OP_WALLET_ADDRESS, OP_WALLET_ADDRESSES, OP_WALLET_DERIVE, OP_WALLET_EXPORT,
    OP_WALLET_GENERATE, OP_WALLET_GENERATE_HD, OP_WALLET_IMPORT, OP_WALLET_RECOVER,
};
use crate::store::Store;

pub fn dispatch(
    store: &mut Store,
    lock: &mut crate::lock::Lock,
    roots: &mut crate::roots::Kept,
    creds: &mut crate::gitcred::Table,
    agents: &mut crate::allowance::Agents,
    req: Request<'_>,
    sender_pid: u32,
) -> Vec<u8> {
    if crate::home::past_homes(req.op, sender_pid, super::registry::owner_of) {
        return encode_response(req.seq, EACCES, &[]);
    }
    // Records kept for a name go to whoever holds it now, before any check.
    super::bond_gate::adopt(store, sender_pid);
    if let Some(refused) = crate::protocol::retired(&req) {
        return refused;
    }
    if crate::protocol::wallet_only(req.op) && !super::vault_gate::allowed(sender_pid) {
        return encode_response(req.seq, EACCES, &[]);
    }
    if nonos_lock::wire::OPS.contains(&req.op) {
        if !crate::protocol::lock_may_ask(req.op, sender_pid, super::registry::owner_of) {
            return encode_response(req.seq, EACCES, &[]);
        }
        return crate::lock::handle(lock, req, sender_pid);
    }
    if nonos_lock::home_wire::OPS.contains(&req.op) {
        if !crate::home::may_ask(req.op, sender_pid, super::registry::owner_of) {
            return encode_response(req.seq, EACCES, &[]);
        }
        let held = lock.keeper.held();
        return crate::home::handle(&mut lock.homes, held, req);
    }
    if nonos_lock::roots_wire::OPS.contains(&req.op) {
        if !crate::protocol::roots_may_ask(req.op, sender_pid, super::registry::owner_of) {
            return encode_response(req.seq, EACCES, &[]);
        }
        return crate::roots::handle(roots, req);
    }
    if nonos_gitcred::wire::OPS.contains(&req.op) {
        if !crate::protocol::gitcred_may_ask(req.op, sender_pid, super::registry::owner_of) {
            return encode_response(req.seq, EACCES, &[]);
        }
        return crate::gitcred::handle(creds, req, sender_pid);
    }
    if nonos_allowance::wire::OPS.contains(&req.op) {
        if !crate::protocol::allowance_may_ask(req.op, sender_pid, super::registry::owner_of) {
            return encode_response(req.seq, EACCES, &[]);
        }
        return handlers::agent(agents, store, req, sender_pid);
    }
    #[cfg(feature = "dev-publish")]
    if crate::devkey::OPS.contains(&req.op) {
        return crate::devkey::handle(req, sender_pid);
    }
    if !super::key_gate::allowed(req.op, sender_pid) {
        return encode_response(req.seq, EACCES, &[]);
    }
    match req.op {
        OP_STORE => handlers::store(store, req, sender_pid),
        OP_RETRIEVE => handlers::retrieve(store, req, sender_pid),
        OP_DELETE => handlers::delete(store, req, sender_pid),
        OP_LOCK => handlers::lock(store, req, sender_pid),
        OP_UNLOCK => handlers::unlock(store, req, sender_pid),
        OP_METADATA => handlers::metadata(store, req, sender_pid),
        OP_COUNT => handlers::count(store, req, sender_pid),
        OP_LIST => handlers::list(store, req, sender_pid),
        OP_WALLET_IMPORT => handlers::wallet_import(store, req, sender_pid),
        OP_WALLET_GENERATE => handlers::wallet_generate(store, req, sender_pid),
        OP_WALLET_GENERATE_HD => handlers::wallet_generate_hd(store, req, sender_pid),
        OP_WALLET_RECOVER => handlers::wallet_recover(store, req, sender_pid),
        OP_WALLET_ADDRESSES => handlers::wallet_addresses(store, req, sender_pid),
        OP_WALLET_DERIVE => handlers::wallet_derive(store, req, sender_pid),
        OP_WALLET_ADDRESS => handlers::wallet_address(store, req, sender_pid),
        OP_WALLET_EXPORT => handlers::wallet_export(store, req, sender_pid),
        OP_SIGN_NOX_STAKE_APPROVE => handlers::sign_stake_approve(store, req, sender_pid),
        OP_SIGN_NOX_STAKE => handlers::sign_stake(store, req, sender_pid),
        OP_SIGN_NOX_UNSTAKE => handlers::sign_unstake(store, req, sender_pid),
        OP_SIGN_NOX_STAKE_LOCKED => handlers::sign_stake_locked(store, req, sender_pid),
        OP_SIGN_TX => handlers::sign_tx(store, req, sender_pid),
        OP_SIGN_TYPED_DATA => handlers::sign_typed(store, req, sender_pid),
        OP_VAULT_SEAL => handlers::vault_seal(store, req, sender_pid),
        OP_SHIELD_MATERIAL => handlers::shield_material(store, req, sender_pid),
        OP_SHIELD_SEAL => handlers::shield_seal(store, req, sender_pid),
        OP_SHIELD_OPEN => handlers::shield_open(store, req, sender_pid),
        OP_VAULT_OPEN => handlers::vault_open(store, req, sender_pid),
        OP_HISTORY_KEY => handlers::history_key(store, req, sender_pid),
        OP_LIST_WALLET_RAILS => handlers::list_wallet_rails(req),
        OP_BACKUP_SEAL => crate::backup::seal(store, req, sender_pid),
        OP_BACKUP_CHECK => crate::backup::check(store, req, sender_pid),
        OP_BACKUP_POLL => crate::backup::poll(store, req, sender_pid),
        OP_BACKUP_OPEN => crate::backup::open(req, sender_pid),
        OP_BACKUP_TAKE => crate::backup::take(store, req, sender_pid),
        _ => encode_response(req.seq, EINVAL, &[]),
    }
}
