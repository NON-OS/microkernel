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
//! The kernel wrappers of a promise, read as text: the frame of a load
//! comes from the promise core alone (allocator/promised.rs, tested over a
//! map in promised_tests.rs), and the drop of the promise gives back what
//! the load left.

const STRETCHED: &str = include_str!("../../../../../src/memory/phys/allocator/stretched.rs");
const FRONT: &str = include_str!("../../../../../src/memory/frame_alloc/manager/promise.rs");

fn body<'a>(text: &'a str, start: &str) -> &'a str {
    let from = text.find(start).expect("the item");
    let len = text[from..].find("\n}\n").expect("its end");
    &text[from..from + len]
}

#[test]
fn a_frame_of_a_load_comes_off_its_promise_and_is_counted() {
    let front = body(FRONT, "impl FramePromise {");
    assert!(front.contains("let frame = self.phys.frame()?;"));
    assert!(front.contains("get_allocator().lock().count_promised();"));
    assert!(!front.contains("alloc()"), "a frame taken outside the promise");
    let phys = body(STRETCHED, "impl PhysPromise {");
    assert!(phys.contains("self.0.take(&mut Locked, |s| allocate_frame(s, AllocFlags::EMPTY));"));
}

#[test]
fn the_drop_of_a_promise_gives_back_what_the_load_left() {
    let drop = body(STRETCHED, "impl Drop for PhysPromise {");
    assert!(drop.contains("if self.0.give_back(&mut Locked) {"));
    assert!(!FRONT.contains("impl Drop"), "one give back, by the phys promise");
}
