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

//! The credential ops. The dispatcher has already held the sender to the
//! names that may ask each op (protocol::gitcred_may_ask); here the pid in
//! each body must be the sender's, as for every other op, and RELEASE also
//! needs the KEYRING capability, asked of the kernel at the call.
//!
//! Buffers that held a token, plaintext or a sealed entry are wiped here as
//! soon as they are done with; the request and the reply themselves are
//! wiped by the runner once the reply is sent (server/answer.rs).

use alloc::vec::Vec;

use nonos_gitcred::index::Index;
use nonos_gitcred::wipe::wipe;
use nonos_gitcred::wire::{
    self, caller, parse_enrol, parse_index, parse_list, parse_load, parse_release, parse_remove,
    put_long, put_short, E_ACCES, E_INVAL, E_SEAL, OK, OP_CRED_ENROL, OP_CRED_INDEX, OP_CRED_LIST,
    OP_CRED_LOAD, OP_CRED_RELEASE, OP_CRED_REMOVE,
};
use nonos_gitcred::{plain, Asker, Entry, Table};
use nonos_libc::{mk_cap_check, mk_time_millis};
use nonos_vault::OVERHEAD;

use super::grant::granted;
use super::seal::{open, seal, ENTRY_RECORD, INDEX_RECORD};
use crate::protocol::{encode_response, Request};

// A sealed entry and a sealed index each fit a u16-length field, so an
// enrolment that seals is always answered with both blobs.
const _: () = assert!(plain::MAX_LEN + OVERHEAD <= u16::MAX as usize);
const _: () = assert!(Index::LEN + OVERHEAD <= u16::MAX as usize);

/// KEYRING, as abi/caps.toml numbers it.
const CAP_KEYRING: u64 = 1 << 28;

/// Today, as a UTC day number. A clock before 1970 reads as day 0.
fn today() -> u32 {
    (mk_time_millis().max(0) / 86_400_000) as u32
}

pub fn handle(table: &mut Table, req: Request<'_>, sender: u32) -> Vec<u8> {
    let Some((pid, body)) = caller(req.payload) else {
        return encode_response(req.seq, E_INVAL, &[]);
    };
    if crate::server::resolve_caller(pid, sender).is_none() {
        return encode_response(req.seq, E_ACCES, &[]);
    }
    let (status, mut body) = match req.op {
        OP_CRED_INDEX => index(table, body),
        OP_CRED_ENROL => enrol(table, body),
        OP_CRED_LOAD => load(table, body),
        OP_CRED_REMOVE => remove(table, body),
        OP_CRED_LIST => list(table, body),
        OP_CRED_RELEASE => release(table, body, sender),
        _ => (E_INVAL, Vec::new()),
    };
    let reply = encode_response(req.seq, status, &body);
    wipe(&mut body);
    reply
}

type Answer = (i32, Vec<u8>);

fn refused(r: nonos_gitcred::Refusal) -> Answer {
    (wire::status(r), Vec::new())
}

fn index(table: &mut Table, body: wire::Frame<'_>) -> Answer {
    let Some(blob) = parse_index(body) else { return (E_INVAL, Vec::new()) };
    let index = match blob {
        None => None,
        Some(b) => match open(INDEX_RECORD, b) {
            Ok(mut plain) => {
                let decoded = Index::decode(&plain);
                wipe(&mut plain);
                match decoded {
                    Some(i) => Some(i),
                    None => return (E_INVAL, Vec::new()),
                }
            }
            Err(_) => return (E_SEAL, Vec::new()),
        },
    };
    match table.take_index(index) {
        Ok(_) => (OK, Vec::new()),
        Err(r) => refused(r),
    }
}

fn sealed_index(table: &Table) -> Result<Vec<u8>, i32> {
    let index = table.index().ok_or(wire::E_NOINDEX)?;
    seal(INDEX_RECORD, index.encode()).map_err(|_| E_SEAL)
}

fn enrol(table: &mut Table, body: wire::Frame<'_>) -> Answer {
    let Some(e) = parse_enrol(body) else { return (E_INVAL, Vec::new()) };
    let entry = Entry {
        generation: 0,
        enrolled_day: 0,
        expiry_day: e.expiry,
        host: e.host.to_vec(),
        prefix: e.prefix.to_vec(),
        user: e.user.to_vec(),
        token: e.token.to_vec(),
    };
    let slot = match table.enrol(entry, today()) {
        Ok(s) => s,
        Err(r) => return refused(r),
    };
    let Some(listed) = table.list().find(|l| l.slot == slot) else {
        return (E_INVAL, Vec::new());
    };
    let generation = listed.entry.generation;
    let mut out = Vec::with_capacity(1 + 4 + 2 * 2 + plain::MAX_LEN + Index::LEN + 2 * OVERHEAD);
    out.push(slot);
    out.extend_from_slice(&generation.to_le_bytes());
    // Not sealed (no TPM, or no entropy): the entry is held for this boot
    // only, and nothing is handed back to keep. E_SEAL with the slot and
    // generation tells the shell to say so; nothing is ever kept in the
    // clear.
    let blobs = seal(ENTRY_RECORD, plain::encode(slot, listed.entry))
        .ok()
        .and_then(|entry| sealed_index(table).ok().map(|index| (entry, index)));
    let Some((entry_blob, index_blob)) = blobs else {
        return (E_SEAL, out);
    };
    // Both fit, by the bounds asserted above.
    if put_long(&mut out, &entry_blob).is_none() || put_long(&mut out, &index_blob).is_none() {
        return (E_INVAL, Vec::new());
    }
    (OK, out)
}

fn load(table: &mut Table, body: wire::Frame<'_>) -> Answer {
    let Some(blob) = parse_load(body) else { return (E_INVAL, Vec::new()) };
    let mut plain = match open(ENTRY_RECORD, blob) {
        Ok(p) => p,
        Err(_) => return (E_SEAL, Vec::new()),
    };
    let decoded = plain::decode(&plain);
    wipe(&mut plain);
    let Some((slot, entry)) = decoded else { return (E_INVAL, Vec::new()) };
    match table.load(slot, entry) {
        Ok(()) => (OK, alloc::vec![slot]),
        Err(r) => refused(r),
    }
}

/// The entry is gone from the table whatever the index's sealing does. If
/// the index cannot be sealed the answer is E_SEAL with no blob, and the
/// shell deletes the entry's kept blob all the same, so the removed token
/// cannot load again next boot under the index it still holds.
fn remove(table: &mut Table, body: wire::Frame<'_>) -> Answer {
    let Some((slot, generation)) = parse_remove(body) else { return (E_INVAL, Vec::new()) };
    if let Err(r) = table.remove(slot, generation) {
        return refused(r);
    }
    match sealed_index(table) {
        Ok(blob) => {
            let mut out = Vec::new();
            match put_long(&mut out, &blob) {
                Some(()) => (OK, out),
                None => (E_INVAL, Vec::new()),
            }
        }
        Err(e) => (e, Vec::new()),
    }
}

fn list(table: &Table, body: wire::Frame<'_>) -> Answer {
    if parse_list(body).is_none() {
        return (E_INVAL, Vec::new());
    }
    let mut out = alloc::vec![0u8];
    let mut count = 0u8;
    for l in table.list() {
        let e = l.entry;
        out.push(l.slot);
        out.extend_from_slice(&e.generation.to_le_bytes());
        out.extend_from_slice(&e.enrolled_day.to_le_bytes());
        out.extend_from_slice(&e.expiry_day.to_le_bytes());
        let fits = put_short(&mut out, &e.host).is_some()
            && put_long(&mut out, &e.prefix).is_some()
            && put_short(&mut out, &e.user).is_some();
        if !fits {
            return (E_INVAL, Vec::new());
        }
        count += 1;
    }
    out[0] = count;
    (OK, out)
}

fn release(table: &mut Table, body: wire::Frame<'_>, sender: u32) -> Answer {
    let Some((scheme, host, path)) = parse_release(body) else { return (E_INVAL, Vec::new()) };
    let asker = Asker {
        // The dispatcher held the sender to an app.terminal* name; the
        // capability is asked here, at the call, never cached.
        may: mk_cap_check(sender, CAP_KEYRING),
        // For exactly the host the table then matches.
        granted: granted(sender, host),
    };
    match table.release(asker, scheme, host, path, today()) {
        Ok((user, token)) => {
            let mut out = Vec::with_capacity(3 + user.len() + token.len());
            if put_short(&mut out, user).is_none() || put_long(&mut out, token).is_none() {
                wipe(&mut out);
                return (E_INVAL, Vec::new());
            }
            (OK, out)
        }
        Err(r) => refused(r),
    }
}
