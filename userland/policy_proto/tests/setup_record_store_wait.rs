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

/*
 * Setup reads what an earlier boot kept only once the store has loaded,
 * however long it loads for, and gives up only on a vfs that stops answering.
 */

use nonos_policy_proto::setup_record::{Next, Store, StoreWait, SILENT_MS};

#[test]
fn a_store_still_loading_is_waited_for_past_any_bound() {
    let mut wait = StoreWait::default();
    for now in (0..10 * SILENT_MS).step_by(1_000) {
        assert_eq!(wait.step(Store::Loading, Some(now)), Next::Wait, "at {now} ms");
    }
    assert_eq!(wait.step(Store::Loading, None), Next::Wait, "no clock is no reason to stop");
    assert_eq!(wait.step(Store::Loaded, Some(10 * SILENT_MS)), Next::Read);
}

#[test]
fn a_silent_vfs_is_given_up_on_after_the_bound() {
    let mut wait = StoreWait::default();
    assert_eq!(wait.step(Store::Silent, Some(5_000)), Next::Wait);
    assert_eq!(wait.step(Store::Silent, Some(5_000 + SILENT_MS - 1)), Next::Wait);
    assert_eq!(wait.step(Store::Silent, Some(5_000 + SILENT_MS)), Next::GiveUp);
}

#[test]
fn an_answer_starts_the_silence_over() {
    let mut wait = StoreWait::default();
    assert_eq!(wait.step(Store::Silent, Some(0)), Next::Wait);
    assert_eq!(wait.step(Store::Loading, Some(SILENT_MS - 1)), Next::Wait);
    assert_eq!(wait.step(Store::Silent, Some(SILENT_MS + 1)), Next::Wait);
    assert_eq!(wait.step(Store::Silent, Some(2 * SILENT_MS)), Next::Wait);
    assert_eq!(wait.step(Store::Silent, Some(2 * SILENT_MS + 1)), Next::GiveUp);
}

#[test]
fn silent_with_no_clock_gives_up() {
    assert_eq!(StoreWait::default().step(Store::Silent, None), Next::GiveUp);
}

#[test]
fn the_answers_map_as_vfs_gives_them() {
    assert_eq!(Store::of(Ok(true)), Store::Loaded);
    assert_eq!(Store::of(Ok(false)), Store::Loading);
    assert_eq!(Store::of(Err(-5)), Store::Silent);
}
