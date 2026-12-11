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

//! kill_model runs what the kernel runs: the lines it stands for, read
//! from the source of the kernel.

const DROP: &str = include_str!("../../../../src/hardware/broker/dma/import/drop.rs");
const FENCE: &str = include_str!("../../../../src/hardware/broker/dma/import/fence.rs");
const LEND: &str = include_str!("../../../../src/hardware/broker/dma/import/lend.rs");
const WIRE: &str = include_str!("../../../../src/hardware/nvme_capsule/client/transport.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("{head} is gone"));
    let rest = &src[at..];
    &rest[..rest.find("\n}\n").expect("a closing brace")]
}

#[test]
fn a_lend_drained_unanswered_is_parked_and_never_unmapped_there() {
    let take = body(DROP, "pub(super) fn take_out(");
    let park = take.find("if !drain_gives_run_back(i) {").expect("the lend test");
    let parked = take.find("super::fence::park(i);").expect("the park");
    let ret = take.find("return;").expect("nothing after the park");
    let unmap = take.find("confine::unmap(").expect("a scanout's unmap");
    assert!(park < parked && parked < ret && ret < unmap);
    let hold_back = body(LEND, "pub(crate) fn hold_back(");
    assert!(hold_back.contains("super::drop::take_out(&gone)"));
    assert!(!hold_back.contains("unmap"), "a failed read unmaps before its answer");
}

#[test]
fn a_park_keeps_the_frames_and_only_a_later_answer_unmaps() {
    let park = body(FENCE, "pub(super) fn park(");
    let hold = park.find("quarantine::hold_lent(phys, len)").expect("frames held");
    let push = park.find("parked.push(").expect("parked");
    assert!(hold < push && !park.contains("unmap"));
    let answered = body(FENCE, "pub(crate) fn answered(");
    assert!(answered.contains("i.pid == driver && fenced(at, sent_at)"));
    // O-K11: the hold ends only after the unmap, its invalidation waited on.
    let unmap = answered.find("confine::unmap(i.pid, i.iova, i.length, true)").expect("unmap");
    let release = answered.find("release(&i.runs)").expect("the hold released");
    let said = answered.find("parked lend fenced; frames returned").expect("the boot log line");
    assert!(unmap < said && said < release);
}

#[test]
fn the_drives_wire_marks_before_the_send_and_fences_on_an_answer() {
    let trip = body(WIRE, "pub(super) fn round_trip(");
    let mark = trip.find("let sent_at = fence::mark();").expect("the mark");
    let send = trip.find("transport::round_trip(").expect("the send");
    let fence = trip.find("fence::answered(state::shared_state().pid(), sent_at);").expect("fence");
    let err = trip.find(".map_err(map_err)?;").expect("only an answer fences");
    assert!(mark < send && send < err && err < fence);
}

#[test]
fn a_driver_letting_the_device_go_drains_its_parked_lends() {
    let pid = body(DROP, "pub fn drop_for_pid(");
    assert!(pid.contains("super::fence::drain(pid, None);"));
    let dev = body(DROP, "pub(in crate::hardware::broker) fn drop_for_device(");
    assert!(dev.contains("super::fence::drain(pid, Some(device_id));"));
    let lend = body(LEND, "pub(crate) fn lend_surface(");
    assert!(lend.contains("super::fence::parked_bytes(driver)"), "parked lends uncounted");
}
