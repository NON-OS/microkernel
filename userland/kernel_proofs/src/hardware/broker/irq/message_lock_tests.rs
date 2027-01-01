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

// The bind table of aarch64 message interrupts is held while the vector
// table of a device is mapped and unmapped, which waits for every other CPU.
// A CPU waiting for the table with interrupts masked has to answer that
// round itself, or neither goes on, so every take goes through
// lock_responsive.

const BIND: &str =
    include_str!("../../../../../../src/hardware/broker/irq/aarch64/message/bind.rs");
const RELEASE: &str =
    include_str!("../../../../../../src/hardware/broker/irq/aarch64/message/release.rs");

#[test]
fn every_wait_for_the_bind_table_answers_a_shootdown() {
    for (name, file, takes) in [("bind.rs", BIND, 1), ("release.rs", RELEASE, 2)] {
        assert_eq!(file.matches("lock_responsive(&BINDS)").count(), takes, "{name}");
        assert!(!file.contains("BINDS.lock()"), "{name}: a wait that answers no shootdown");
    }
}
