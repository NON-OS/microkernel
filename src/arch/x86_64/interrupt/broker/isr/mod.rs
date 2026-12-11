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

//! Per-vector ISR entries for the broker IRQ pool. Each entry is an
//! `extern "x86-interrupt"` function the IDT can install directly.
//! All entries tail-call the broker dispatcher with their own vector
//! number; the dispatcher does the bookkeeping and acks the LAPIC.
//!
//! The pool covers 64 vectors at `BROKER_VEC_MIN..=BROKER_VEC_MAX`
//! (`0x81..=0xC0`). Both legacy INTx grants and MSI/MSI-X grants
//! terminate here: the LAPIC vectors them to one of these entries
//! whether the IO-APIC or an MSI-X table did the original routing.
//!
//! `gate` holds the one body every entry shares, `gates` stamps it out
//! once per vector, and `table` lists the entries in vector order.

mod gate;
mod gates;
mod table;

pub use gates::*;
pub use table::{IrqHandler, ENTRIES};
