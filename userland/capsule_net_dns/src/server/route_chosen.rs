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
//! The chosen network of the person, as a lookup asks it (`lookup_route` holds
//! the rule). A store that does not answer is not Direct.

use core::sync::atomic::{AtomicU8, Ordering};

use nonos_libc::slice::bytes::debug_line;
use nonos_libc::{mk_cap_check, mk_getpid};

use super::lookup_route::lookup_route;

/* Said once per refusal, without the name, which the log does not keep. */
const REFUSED: &[u8] = b"[DNS] lookup refused: the chosen network is not Direct, \
and the name would be sent to the resolver in the clear\n";

/// Whether the person chose Direct, read and mapped by nonos_route_choice.
fn direct_chosen() -> bool {
    nonos_route_choice::read().choice.is_direct()
}

/// Whether a request with `op` may be served, said in the log when refused
/// and this capsule holds Debug.
pub fn lookup_allowed(op: u16) -> Result<(), u16> {
    lookup_route(op, direct_chosen).inspect_err(|_| {
        if may_log() {
            debug_line(REFUSED.as_ref());
        }
    })
}

/* Debug, 0x100, is not in the manifest of this capsule: without it MkDebug is
 * refused, and the kernel logs each refusal, a line for every lookup off
 * Direct. Asked of the kernel once (MkCapCheck); 0 unknown, 1 no, 2 yes. */
static DEBUG: AtomicU8 = AtomicU8::new(0);

fn may_log() -> bool {
    if DEBUG.load(Ordering::Relaxed) == 0 {
        let held = mk_cap_check(mk_getpid(), 0x100);
        DEBUG.store(if held { 2 } else { 1 }, Ordering::Relaxed);
    }
    DEBUG.load(Ordering::Relaxed) == 2
}
