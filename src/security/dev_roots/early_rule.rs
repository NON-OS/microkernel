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

//! The gate of an enrol on the restore of the kept roots: op 14 settles it
//! once a boot, and ASK_ENROL waits for it. It opens once op 14 has
//! decided, whatever it decided, except when the machine has a key it
//! could not derive: then a list on the disk could be neither checked nor
//! safely written over, so enrolment and every seal stay shut for the
//! boot and the file is left as it is. A list handed in that no TPM
//! answered for opens enrolment but seals nothing for the boot: the TPM
//! driver answers "no TPM" for a part that is there and fails as well,
//! and the list of the full sealed length was likely sealed by one. The
//! one record of an enrol asked before is written the first time a boot
//! refuses one, and never again that boot, so a store that asks in a
//! loop fills nothing.

use core::sync::atomic::{AtomicBool, Ordering};

/// What op 14 found of the seal key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Not asked for: no list was handed in, or none of its length.
    Unasked,
    Held,
    /// A list was handed in and no TPM answered for its key: none, or one
    /// that is there and fails. Nothing on the disk is written over.
    Unchecked,
    /// The TPM is there but the key could not be derived.
    Failed,
}

/// The state of one boot.
pub struct Gate {
    called: AtomicBool,
    settled: AtomicBool,
    enrol_shut: AtomicBool,
    seal_shut: AtomicBool,
}

/// The gate of this boot.
pub static GATE: Gate = Gate::boot();

impl Gate {
    /// The gate as a boot starts: op 14 not called and not settled, so no
    /// enrol is taken yet; sealing allowed.
    pub const fn boot() -> Gate {
        Gate {
            called: AtomicBool::new(false),
            settled: AtomicBool::new(false),
            enrol_shut: AtomicBool::new(false),
            seal_shut: AtomicBool::new(false),
        }
    }

    /// True for the first call of the boot alone: a later restore could
    /// bring back a root the person removed since.
    pub fn first(&self) -> bool {
        !self.called.swap(true, Ordering::SeqCst)
    }

    /// Settle the boot on what op 14 found of `key`. A failed key shuts
    /// enrolment and seals, an unchecked list seals, for the rest of the
    /// boot, whatever comes after.
    pub fn settle(&self, key: Key) {
        if key == Key::Failed {
            self.enrol_shut.store(true, Ordering::SeqCst);
        }
        if matches!(key, Key::Failed | Key::Unchecked) {
            self.seal_shut.store(true, Ordering::SeqCst);
        }
        self.settled.store(true, Ordering::SeqCst);
    }

    /// Whether ASK_ENROL may be asked.
    pub fn open(&self) -> bool {
        self.settled.load(Ordering::SeqCst) && !self.enrol_shut.load(Ordering::SeqCst)
    }

    /// Whether a list may be sealed, and so written over the file.
    pub fn may_seal(&self) -> bool {
        !self.seal_shut.load(Ordering::SeqCst)
    }
}

/// Whether op 14 settled this boot with enrolment open.
pub fn restored() -> bool {
    GATE.open()
}

/// What the person reads in the audit log.
pub const EARLY: &str = "release enrolment asked before the kept roots were restored; refused";

/// Call `record` the first time `noted` is found unset, and set it.
pub fn record_once(noted: &AtomicBool, record: impl FnOnce(&'static str)) {
    if !noted.swap(true, Ordering::SeqCst) {
        record(EARLY);
    }
}
