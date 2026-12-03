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

//! The unclaimed NMI counts' line in the dump a timed-out round prints. The
//! NMI handler only counts what it could not claim (nmi_record.rs); this is
//! where the counts are read, because a round that never got its ack has
//! just sent NMI kicks, and an unknown or hardware NMI landing on the cpu
//! that owed the ack is one of the things the dump has to tell apart.

pub(super) fn line() {
    let nmi = crate::interrupts::handlers::exceptions::nmi_record::nmi_counts();
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[SMP] nmi unclaimed parity=").dec(nmi.memory_parity);
    l.str(b" iochk=").dec(nmi.io_channel_check);
    l.str(b" watchdog=").dec(nmi.watchdog);
    l.str(b" unknown=").dec(nmi.unknown);
    l.str(b" last_rip=");
    if crate::security::is_production_mode() {
        l.str(b"[ADDR]");
    } else {
        l.hex(nmi.last_rip);
    }
    l.end();
}
