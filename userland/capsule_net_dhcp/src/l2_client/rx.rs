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

//! `poll_frame`: takes one inbound frame (up to 1514 bytes) from net.l2 with
//! OP_POLL_FRAME; errno 8 means empty and errno 5 means no link.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::ipc_call;

use super::header::{parse_response, write_request};
use super::seq;
use super::wire::{L2_HDR_LEN, OP_POLL_FRAME};

const MAX_FRAME: usize = 1514;
const ERRNO_RX_EMPTY: u16 = 8;
const ERRNO_NO_LINK: u16 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RxError {
    SendFailed,
    BadResponse,
    Empty,
    NoLink,
    Other(u16),
}

// Drain one inbound frame. The caller filters of DHCP for the DHCP
// echo signature (BOOTP cookie + matching XID) and ignores
// everything else.
pub fn poll_frame(l2_port: u32) -> Result<Vec<u8>, RxError> {
    let mut req = [0u8; L2_HDR_LEN];
    let rid = seq::next();
    write_request(&mut req, OP_POLL_FRAME, rid, 0);
    let mut resp = vec![0u8; L2_HDR_LEN + MAX_FRAME];
    let n = ipc_call(l2_port as u64, &req[..L2_HDR_LEN], &mut resp[..], 0);
    if n < 0 {
        return Err(RxError::SendFailed);
    }
    // Only the bytes that came back are the reply.
    if n as usize > resp.len() {
        return Err(RxError::BadResponse);
    }
    resp.truncate(n as usize);
    let (op, errno, _, plen) = parse_response(&resp).ok_or(RxError::BadResponse)?;
    if op != OP_POLL_FRAME {
        return Err(RxError::BadResponse);
    }
    if errno == ERRNO_RX_EMPTY {
        return Err(RxError::Empty);
    }
    if errno == ERRNO_NO_LINK {
        return Err(RxError::NoLink);
    }
    if errno != 0 {
        return Err(RxError::Other(errno));
    }
    let want = L2_HDR_LEN + plen as usize;
    if want > resp.len() {
        return Err(RxError::BadResponse);
    }
    Ok(resp[L2_HDR_LEN..want].to_vec())
}
