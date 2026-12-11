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

use core::cell::Cell;
use core::marker::PhantomData;

use super::lock::{Mutex, MutexGuard};

// Whether T is Sync, read without requiring it: the inherent method applies
// only when T: Sync, and the default of the trait answers otherwise.
struct Probe<T: ?Sized>(PhantomData<T>);
trait NotSync {
    fn sync(&self) -> bool {
        false
    }
}
impl<T: ?Sized> NotSync for Probe<T> {}
impl<T: ?Sized + Sync> Probe<T> {
    fn sync(&self) -> bool {
        true
    }
}

#[test]
fn a_guard_over_a_sync_value_is_sync() {
    assert!(Probe::<MutexGuard<'static, u64>>(PhantomData).sync());
}

#[test]
fn a_guard_over_a_cell_is_not_sync() {
    // Mutex<Cell<u8>> is Sync (Cell is Send); its guard must not be.
    assert!(Probe::<Mutex<Cell<u8>>>(PhantomData).sync());
    assert!(!Probe::<MutexGuard<'static, Cell<u8>>>(PhantomData).sync());
}

#[test]
fn the_guard_still_locks_and_unlocks() {
    let m = Mutex::new(Cell::new(1u8));
    m.lock().unwrap_or_else(|e| e.into_inner()).set(2);
    assert_eq!(m.lock().unwrap_or_else(|e| e.into_inner()).get(), 2);
}
