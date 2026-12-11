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

//! The DMAR walk and the requester id driven by a closure, for tests and
//! seeded tables: the functions of the kernel take a trait so the extraction
//! translates them, and these adapt a closure to it.

use super::dmar_ioapic::IoapicScope;
use super::dmar_ioapic_source::{source_id, Secondary};
use super::dmar_walk::{walk_structures, Each, Walked};

struct EachFn<F>(F);

impl<F: FnMut(u16, &[u8])> Each for EachFn<F> {
    fn each(&mut self, kind: u16, structure: &[u8]) {
        (self.0)(kind, structure)
    }
}

struct Bridges<F>(F);

impl<F: Fn(u8, u8, u8) -> Option<u8>> Secondary for Bridges<F> {
    fn secondary(&self, bus: u8, device: u8, function: u8) -> Option<u8> {
        (self.0)(bus, device, function)
    }
}

/// `walk_structures`, calling `each(kind, structure)`.
pub fn walk(table: &[u8], each: impl FnMut(u16, &[u8])) -> Walked {
    walk_structures(table, &mut EachFn(each))
}

/// `source_id`, reading the secondary bus of each bridge with `secondary`.
pub fn source(s: &IoapicScope, secondary: impl Fn(u8, u8, u8) -> Option<u8>) -> Option<u16> {
    source_id(s, &Bridges(secondary))
}
