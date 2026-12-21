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

//! OP_WRITE_PCM: a chunk of PCM taken into the queue, or E_AGAIN when the
//! queue has no room for it.

use crate::audio::PcmQueue;
use crate::protocol::{Request, E_AGAIN, E_INVAL, E_OK, HDR_LEN, MAX_PCM_CHUNK};
use crate::server::error::reply_with_status;

pub fn handle(q: &mut PcmQueue, req: &Request, msg: &[u8], tx: &mut [u8]) {
    let want = req.payload_len as usize;
    let avail = msg.len().saturating_sub(HDR_LEN);
    if want == 0 || want > MAX_PCM_CHUNK || want > avail {
        reply_with_status(tx, req, E_INVAL);
        return;
    }
    if q.is_full_for(want) {
        reply_with_status(tx, req, E_AGAIN);
        return;
    }
    q.push(&msg[HDR_LEN..HDR_LEN + want]);
    reply_with_status(tx, req, E_OK);
}
