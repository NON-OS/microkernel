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

//! Kernel-side capsule IPC round-trip. The crypto, entropy, and vfs
//! capsules all need the same protocol-agnostic dance: capture the
//! the generation of capsule, enqueue the request, drain the reply inbox
//! while re-checking liveness and generation, reject stale or foreign
//! replies. The four wire-shape errors live here as `TransportError`;
//! per-capsule error types map them through `.map_err`.

extern crate alloc;

mod frame;
mod round_trip;

pub use super::transport_lock::{lock_yielding, try_lock_recorded};
pub use frame::{
    decode_v1_response, encode_request, next_request_id, try_encode_request, DecodedResponse,
    ResponseBytes, TransportError, FRAME_HDR_LEN,
};
pub use round_trip::round_trip;
