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

//! driver.gpio0 as the doorbell handler asks it: the shipping wire and its
//! Doorbell, and a look whose answer the test sets, as no gpio0 serves in
//! this crate. What the handler does with the answer is the shipping code.

use std::cell::{Cell, RefCell};

#[path = "../../capsule_driver_i2c_pci/src/gpio0/wire.rs"]
pub mod wire;

pub use wire::Doorbell;

/// What a test has the GPIO controller answer for a line, in place of a
/// fixed answer: a model of the controller behind it.
pub type Asked = Box<dyn FnMut(&Doorbell) -> Option<bool>>;

thread_local! {
    static ANSWER: Cell<Option<bool>> = const { Cell::new(None) };
    static ASKED: RefCell<Option<Asked>> = const { RefCell::new(None) };
}

/// What every look answers from now on this thread: whether the line rang,
/// or None for a gpio0 that does not answer.
pub fn answer(rang: Option<bool>) {
    ANSWER.with(|a| a.set(rang));
}

/// Have `by` answer each look from now on on this thread; `None` goes back
/// to the fixed answer.
pub fn asked_of(by: Option<Asked>) {
    ASKED.with(|a| *a.borrow_mut() = by);
}

pub fn look(db: &Doorbell) -> Option<bool> {
    let asked = ASKED.with(|a| a.borrow_mut().as_mut().map(|by| by(db)));
    asked.unwrap_or_else(|| ANSWER.with(Cell::get))
}
