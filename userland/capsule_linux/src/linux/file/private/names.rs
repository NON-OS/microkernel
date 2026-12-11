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

//! What each family keeps to itself.
//!
//! The Linux tree is one tree for every guest on the machine. A scratch
//! directory in it would be a name two guests share, and a file left there a
//! message from one to the other. These prefixes live instead under a root of
//! the family, named by a random id and outside `/linux`, so no path a
//! guest can write reaches those of another family, and it is cleared at the end.

use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub use super::rule::PRIVATE;

const BASE: &[u8] = b"/linux-private/";

static ID: AtomicU64 = AtomicU64::new(0);
static INSTALLING: AtomicBool = AtomicBool::new(false);

/// Draw the id of this family from the source of the kernel. False if it cannot.
pub fn choose() -> bool {
    let mut id = [0u8; 8];
    if nonos_libc::crypto_random(id.as_mut_ptr(), id.len()) < 0 {
        return false;
    }
    ID.store(u64::from_le_bytes(id), Ordering::Relaxed);
    true
}

/// True when `visible` is in the home of the family (home.rs), once it is open.
pub fn in_home(visible: &[u8]) -> bool {
    super::rule::home_for(visible, crate::linux::app::home()) && super::home::root().is_some()
}

/// The store root the private prefixes of this family live under.
pub fn root() -> Vec<u8> {
    let mut out = Vec::from(BASE);
    out.extend_from_slice(alloc::format!("{:016x}", ID.load(Ordering::Relaxed)).as_bytes());
    out
}

/// True when `visible` is one of the private prefixes or below one
/// (rule.rs), a home only when the policy of the program grants one.
pub fn is_private(visible: &[u8]) -> bool {
    super::rule::private_for(visible, crate::linux::app::home())
}

/// Only the install path writes the shared tree; a running guest never does.
pub fn allow_shared_writes() {
    INSTALLING.store(true, Ordering::Relaxed);
}

pub fn shared_writes_allowed() -> bool {
    INSTALLING.load(Ordering::Relaxed)
}
