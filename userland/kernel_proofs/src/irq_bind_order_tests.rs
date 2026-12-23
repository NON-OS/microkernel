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

//! aarch64 MkIrqBind takes the slot of the line before it touches the line
//! (NKA-2026-088). configure disables the line to rewrite its trigger, and a
//! second bind was refused AlreadyBound only after it, so the first holder
//! interrupt stayed off and nothing turned it on again.

const BIND: &str = include_str!("../../../src/hardware/broker/irq/aarch64/bind.rs");

#[test]
fn the_slot_is_taken_before_the_line_is_configured_and_given_back_on_failure() {
    let take = BIND
        .find("pending_alloc::alloc(req.irq_source, pid, req.device_id, claim.epoch)")
        .expect("the slot");
    let configure = BIND.find("super::trigger::configure(req.irq_source, edge)").expect("the line");
    assert!(take < configure, "the line is touched before a second bind is refused");
    let failed = &BIND[configure..];
    let failed = &failed[..failed.find("    }\n").expect("the arm")];
    assert!(failed.contains("pending_find::free(e);"), "a failed configure keeps the slot");
}
