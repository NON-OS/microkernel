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

//! What the family's tree shows, decided once by the program it was started
//! for. /home and /root are the family's own only when its policy grants
//! FILES_HOME; otherwise they are the shared tree's, read-only. /models is
//! there only when it grants MODELS_RO. A program exec'd later runs inside
//! the first one's box, so the first one's grant bounds the family. Its
//! listing is the one SERVE_ONE names to the kernel (listing()). Whether the
//! family runs the programs it makes is decided here too (made_here.rs).

use core::cell::Cell;
use core::sync::atomic::{AtomicBool, Ordering};

use nonos_linux_policy::mask::{grants, FILES_HOME, MODELS_RO};

use super::identity::AppIdentity;
use super::made_here::runs_what_it_makes;

/// Nothing is granted until a program is proved into the family.
static HOME: AtomicBool = AtomicBool::new(false);
static MODELS: AtomicBool = AtomicBool::new(false);
static MAKES: AtomicBool = AtomicBool::new(false);

struct Listing(Cell<[u8; 32]>);

/*
 * SAFETY: the serve loop is the only thread in this capsule that reaches the
 * listing; guest threads run in their own processes and only trap into it.
 */
unsafe impl Sync for Listing {}

static LISTING: Listing = Listing(Cell::new([0; 32]));

/// The tree the family started for `app` sees, the listing it was bound to,
/// and whether it runs what it makes, `boxed` when a box of its own holds it.
pub fn grant(app: &AppIdentity, boxed: bool) {
    let (listing, program) = (&app.policy.listing_id, &app.policy.program_blake3);
    let makes = runs_what_it_makes(listing, program, app.mask, boxed);
    MAKES.store(makes, Ordering::Relaxed);
    HOME.store(grants(app.mask, FILES_HOME), Ordering::Relaxed);
    MODELS.store(grants(app.mask, MODELS_RO), Ordering::Relaxed);
    LISTING.0.set(app.policy.listing_id);
}

/// The listing key bind.rs bound and checked when the family started, not
/// an exec'd program's: the run's, which the kernel pairs with the capsule
/// SERVE_ONE serves (MkServeOne).
pub fn listing() -> [u8; 32] {
    LISTING.0.get()
}

/// Whether /home and /root are the family's own.
pub fn home() -> bool {
    HOME.load(Ordering::Relaxed)
}

/// Whether /models is there at all.
pub fn models() -> bool {
    MODELS.load(Ordering::Relaxed)
}

/// Whether the file at `path` is in the folders of the family alone, where
/// only its own programs write, and the family runs what it makes.
pub fn made_here(path: &[u8]) -> bool {
    MAKES.load(Ordering::Relaxed) && crate::linux::file::is_private(path)
}
