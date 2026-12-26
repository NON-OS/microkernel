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

//! The capsule lifecycle the kernel's crypto client asks through: the wire
//! frames as the kernel builds them, a lock, and a round trip that answers
//! with the reply this thread sets, keeping a copy of what it was asked.

/// The capsule a client asks: none is ever down here.
pub struct CapsuleState;

impl Default for CapsuleState {
    fn default() -> Self {
        Self::new()
    }
}

impl CapsuleState {
    pub const fn new() -> Self {
        Self
    }
}

extern crate alloc;

#[path = "../../../../src/services/lifecycle/transport/frame.rs"]
mod frame;

pub mod transport {
    use std::cell::{Cell, RefCell};

    pub use super::frame::{
        decode_v1_response, encode_request, next_request_id, try_encode_request, DecodedResponse,
        ResponseBytes, TransportError,
    };

    std::thread_local! {
        static REFUSE: Cell<bool> = const { Cell::new(false) };
        static REPLY: RefCell<(i32, Vec<u8>)> = const { RefCell::new((0, Vec::new())) };
        static ASKED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    /// The status and body the next round trip of this thread answers.
    pub fn answer(status: i32, body: &[u8]) {
        REFUSE.set(false);
        REPLY.with(|r| *r.borrow_mut() = (status, body.to_vec()));
    }

    /// The next round trip of this thread finds the capsule gone.
    pub fn refuse() {
        REFUSE.set(true);
    }

    /// A copy of the request the last round trip of this thread was sent.
    pub fn asked() -> Vec<u8> {
        ASKED.with(|a| a.borrow().clone())
    }

    pub fn lock_yielding(lock: &'static spin::Mutex<()>) -> spin::MutexGuard<'static, ()> {
        lock.lock()
    }

    pub fn round_trip(
        _request_id: u32,
        request: &[u8],
        _sender_name: &str,
        _reply_inbox: &str,
        _state: &'static super::CapsuleState,
        _decode: fn(&[u8]) -> Option<DecodedResponse<'_>>,
    ) -> Result<ResponseBytes, TransportError> {
        // The lifecycle's own copies of the request and the reply are its
        // own to take: the heap a test runs out is the client's alone.
        crate::heap::unrefused(|| {
            ASKED.with(|a| *a.borrow_mut() = request.to_vec());
            if REFUSE.get() {
                return Err(TransportError::Dead);
            }
            let (status, body) = REPLY.with(|r| r.borrow().clone());
            Ok(ResponseBytes { status, body })
        })
    }
}
