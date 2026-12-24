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

//! `crate::restore` as the get path asks it: the real rule of which reads
//! wait, over a settled flag each test sets for its own thread.

use std::cell::Cell;

use nonos_policy_proto::Field;

#[path = "../../capsule_policy/src/restore/awaits.rs"]
pub mod awaits;
#[path = "../../capsule_policy/src/restore/chosen.rs"]
pub mod chosen;
#[path = "../../capsule_policy/src/restore/stage.rs"]
pub mod stage;
#[path = "../../capsule_policy/src/restore/values.rs"]
pub mod values;

#[path = "../../capsule_policy/src/restore/apply.rs"]
pub mod apply;

/// Put back a settings record read from the disk, as the restore does.
pub fn put_back(raw: &[u8]) {
    values::apply(raw);
}

/// Put back the answers setup kept, which come first.
pub fn put_back_answers(raw: &[u8]) {
    match nonos_policy_proto::setup_record::check_record(raw) {
        Ok(record) => apply::apply(record),
        Err(why) => apply::refused(why.name()),
    }
}

thread_local! {
    static SETTLED: Cell<bool> = const { Cell::new(true) };
}

/// Set whether the restore has finished, for this thread's requests.
pub fn set_settled(settled: bool) {
    SETTLED.with(|s| s.set(settled));
}

pub fn awaits_restore(field: Field) -> bool {
    awaits::awaits(field, SETTLED.with(|s| s.get()))
}

/// Whether the restore has finished, as this thread's requests see it.
pub fn settled() -> bool {
    SETTLED.with(|s| s.get())
}

/// The stand-in store has no other files to walk.
pub fn store_whole() -> bool {
    true
}

/// Put back the values of a kept settings record, as the restore does.
pub fn apply_values(raw: &[u8]) {
    values::apply(raw);
}
