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

//! A setting changed while the restore runs keeps its new value: the
//! values an earlier boot kept go back on every other field, never on one
//! Settings changed since, which it was told was made (restore/chosen.rs).

use nonos_libc::SETTER_PID;
use nonos_policy_proto::settings_record::{encode, Value};
use nonos_policy_proto::{Field, Header, E_OK, HDR_LEN, KIND_BOOL, OP_SET};

use crate::restore::{apply_values, chosen, set_settled};
use crate::server::serve::serve;
use crate::store::get_bool;

fn set(field: Field, on: bool) -> u16 {
    let _ = nonos_libc::take_replies();
    let mut f = vec![0u8; HDR_LEN];
    let hdr =
        Header { op: OP_SET, field: field as u32, kind: KIND_BOOL, status: 0, payload_len: 1 };
    hdr.encode(&mut f);
    f.push(on as u8);
    serve(SETTER_PID, &f);
    let replies = nonos_libc::take_replies();
    Header::decode(&replies[0].1).unwrap().status
}

#[test]
fn a_field_set_while_the_restore_runs_keeps_the_new_value_and_others_come_back() {
    set_settled(false);
    assert_eq!(set(Field::LockOnLid, false), E_OK);
    let kept =
        encode([(Field::LockOnLid, Value::Bool(true)), (Field::AlertSounds, Value::Bool(false))]);
    apply_values(&kept);
    assert_eq!(get_bool::get(Field::LockOnLid), Some(false), "the change was undone");
    assert_eq!(get_bool::get(Field::AlertSounds), Some(false), "the kept value did not come back");
    assert!(chosen::any(), "the keeper would take the store as written");
    set_settled(true);
}

#[test]
fn a_field_set_once_the_restore_finished_is_not_held_back() {
    set_settled(true);
    assert_eq!(set(Field::ClockFormat24, true), E_OK);
    assert!(!chosen::kept_back(Field::ClockFormat24));
}
