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

//! `OP_PUBLISH_LOCAL`: a one-entry index a developer signed on this machine.
//! The body is the index blob alone. Kept beside the operator catalogue and
//! listed with it, never as signed by the operator (ingest/load/local.rs).

use crate::ingest::{load_local, IngestError};
use crate::protocol::{Request, E_EXIST, E_INVAL, E_KEYREJECTED, E_MSGSIZE, E_STALE};
use crate::server::error::reply_status;
use crate::store::{NotKept, Store};
use crate::verify::Verifier;

pub(crate) fn handle<V: Verifier>(
    store: &mut Store,
    verifier: &V,
    body: &[u8],
    req: &Request,
    tx: &mut [u8],
) {
    let status = match load_local(body, verifier) {
        Ok(verified) => match store.keep_local(verified) {
            Ok(()) => 0,
            Err(NotKept::Held) => E_EXIST,
            Err(NotKept::Full) => E_MSGSIZE,
            Err(NotKept::Stale) => E_STALE,
        },
        Err(IngestError::SignatureRefused) => E_KEYREJECTED,
        Err(_) => E_INVAL,
    };
    reply_status(tx, req, status);
}
