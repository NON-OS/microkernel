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

//! The APIC entry points: `init` brings up the local APIC and IOAPIC, and
//! `is_init` reports whether both are up.

use super::ioapic::{init_ioapic, IOAPIC_INIT};
use super::local::{init_local_apic, LAPIC_INIT};
use core::sync::atomic::Ordering;

pub fn init() {
    init_local_apic();
    init_ioapic();
}

pub fn is_init() -> bool {
    LAPIC_INIT.load(Ordering::Relaxed) && IOAPIC_INIT.load(Ordering::Relaxed)
}
