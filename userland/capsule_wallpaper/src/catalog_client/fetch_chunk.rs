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

use nonos_libc::ipc_call;

use super::proto::{Header, CHUNK_MAX, E_OK, HDR_LEN, OP_GET_CHUNK};

pub fn fetch_chunk(
    catalog_port: u32,
    index: u32,
    offset: u32,
    buf: &mut [u8],
    timeout_ms: u64,
) -> Option<u32> {
    let req = Header { op: OP_GET_CHUNK, status: 0, index, offset, payload_len: 0 };
    req.encode(buf.get_mut(..HDR_LEN)?);
    // The request is copied out: the answer is written over the same buffer.
    let mut head = [0u8; HDR_LEN];
    head.copy_from_slice(&buf[..HDR_LEN]);
    let n = ipc_call(catalog_port as u64, &head, &mut buf[..], timeout_ms);
    if n <= 0 || (n as usize) < HDR_LEN {
        return None;
    }
    let hdr = Header::decode(buf.get(..HDR_LEN)?)?;
    if hdr.status != E_OK || hdr.op != OP_GET_CHUNK {
        return None;
    }
    if hdr.index != index || hdr.offset != offset {
        return None;
    }
    if hdr.payload_len == 0 || hdr.payload_len as usize > CHUNK_MAX {
        return None;
    }
    let body_end = HDR_LEN.checked_add(hdr.payload_len as usize)?;
    if body_end > n as usize {
        return None;
    }
    Some(hdr.payload_len)
}
