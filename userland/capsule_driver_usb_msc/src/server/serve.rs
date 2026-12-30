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

//! What the server keeps, and its two halves: a request served in a window
//! of its own, and one step of the search for the device, or of its check,
//! in another. Every call to driver.xhci0 in either waits at most what its
//! window has left. A request has one deadline, `REQUEST_DEADLINE_MS` from
//! when it came into the inbox, that the step it waited behind, its window
//! and every reset in it share (xhci/window.rs `Bound`): it is answered
//! inside the kernel's 35 s wait for a reply (services/lifecycle/
//! reply_wait.rs). A block request with less than `START_FLOOR_MS` left is
//! answered `E_BUSY` at once and the device is not touched, so the kernel
//! sends it again (hardware/usb_msc_capsule/transport.rs) and a write is
//! never made twice. A step has a hard end of its own, `STEP_BOUND_MS`.

use super::dispatch::dispatch;
use super::respond;
use crate::clock::now_ms;
use crate::disk::RECOVERY_MS;
use crate::protocol::{parse, refused, E_BUSY, E_INVAL};
use crate::protocol::{OP_BLK_CAPACITY, OP_BLK_FLUSH, OP_BLK_READ, OP_BLK_WRITE};
use crate::scan::step_window::{SEARCH_STEP_MS, STEP_MS};
use crate::scan::Scanner;
use crate::state::State;
use crate::xhci::{room_ms, Bound, Window};

/// One block request's window, inside its deadline.
const REQUEST_MS: u64 = 18_000;
/// Everything done for a request ends this long after it came: the step it
/// waited behind, its window and the reset after a command that failed.
/// The kernel waits 35 s.
pub const REQUEST_DEADLINE_MS: u64 = 30_000;
/// The least a block request is begun with: one whole call to driver.xhci0
/// (xhci/call.rs).
pub const START_FLOOR_MS: u64 = 12_000;
/// The hard end of a step, its reset included.
pub const STEP_BOUND_MS: u64 = 15_000;

const _: () = assert!(REQUEST_MS + RECOVERY_MS <= REQUEST_DEADLINE_MS);
const _: () = assert!(STEP_BOUND_MS + START_FLOOR_MS <= REQUEST_DEADLINE_MS);
const _: () = assert!(SEARCH_STEP_MS <= STEP_BOUND_MS && STEP_MS + RECOVERY_MS <= STEP_BOUND_MS);

pub struct Server {
    /// The bound device's transport: tags, counters, its residue quirk.
    pub state: State,
    /// The codec ops' own, so they never touch the bound device's.
    pub codec: State,
    pub scanner: Scanner,
}

impl Server {
    pub fn new() -> Self {
        Self { state: State::new(), codec: State::new(), scanner: Scanner::new() }
    }

    /// One frame from `sender`, queued at uptime `queued_ms`. A frame that
    /// does not parse is answered with a refusal, since its caller waits in
    /// its call for a reply.
    pub fn serve(&mut self, sender: u32, frame: &[u8], tx: &mut [u8], queued_ms: u64) {
        let Some((req, body)) = parse(frame) else {
            let _ = respond::status(sender, &refused(frame), E_INVAL, tx);
            return;
        };
        let _bound = Bound::until(queued_ms.saturating_add(REQUEST_DEADLINE_MS));
        let block = matches!(req.op, OP_BLK_CAPACITY | OP_BLK_READ | OP_BLK_WRITE | OP_BLK_FLUSH);
        if block && room_ms(START_FLOOR_MS) < START_FLOOR_MS {
            let _ = respond::status(sender, &req, E_BUSY, tx);
            return;
        }
        let _window = Window::open(REQUEST_MS);
        dispatch(self, sender, req, body, tx);
    }

    /// One step of the search for the device, or of its check.
    pub fn step(&mut self) {
        let now = now_ms().unwrap_or(0);
        let _bound = Bound::until(now.saturating_add(STEP_BOUND_MS));
        let _window = Window::open(self.scanner.step_ms());
        self.scanner.step(&mut self.state);
    }
}
