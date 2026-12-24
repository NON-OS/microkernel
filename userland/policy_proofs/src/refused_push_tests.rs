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

//! A setting the kernel refuses is answered as refused and stays as it was.
//! Before, the push was made and its answer dropped: Settings was told the
//! change was made and showed it, while the kernel kept the earlier value.

use nonos_libc::{refuse_push, take_replies, SETTER_PID};
use nonos_policy_proto::{
    Field, Header, E_OK, E_REFUSED, HDR_LEN, KIND_BOOL, KIND_I8, KIND_STR, OP_SET,
};

use crate::push::kernel_field::{HOSTNAME, KEEP_ACROSS_BOOTS, TIMEZONE_OFFSET};
use crate::server::serve::serve;
use crate::store::{get_bool, get_i8, get_str, STRING_CAP};

fn set(field: Field, kind: u8, payload: &[u8]) -> u16 {
    let _ = take_replies();
    let mut f = vec![0u8; HDR_LEN];
    let hdr = Header {
        op: OP_SET,
        field: field as u32,
        kind,
        status: 0,
        payload_len: payload.len() as u16,
    };
    hdr.encode(&mut f);
    f.extend_from_slice(payload);
    serve(SETTER_PID, &f);
    let replies = take_replies();
    Header::decode(&replies[0].1).unwrap().status
}

fn hostname() -> Vec<u8> {
    let mut buf = [0u8; STRING_CAP];
    let n = get_str::get(Field::Hostname, &mut buf).unwrap_or(0);
    buf[..n].to_vec()
}

#[test]
fn a_refused_time_zone_is_answered_and_kept_as_it_was() {
    refuse_push(0);
    assert_eq!(set(Field::Timezone, KIND_I8, &[3]), E_OK);
    refuse_push(TIMEZONE_OFFSET);
    assert_eq!(set(Field::Timezone, KIND_I8, &[(-5i8) as u8]), E_REFUSED);
    assert_eq!(get_i8::get(Field::Timezone), Some(3), "the refused value was kept");
    refuse_push(0);
}

#[test]
fn a_refused_host_name_is_answered_and_kept_as_it_was() {
    refuse_push(0);
    assert_eq!(set(Field::Hostname, KIND_STR, b"before"), E_OK);
    refuse_push(HOSTNAME);
    assert_eq!(set(Field::Hostname, KIND_STR, b"after"), E_REFUSED);
    assert_eq!(hostname(), b"before".to_vec(), "the refused name was kept");
    refuse_push(0);
}

#[test]
fn keeping_the_kernel_refused_stays_off() {
    // No other test here turns keeping on, and once on it stays on.
    assert_eq!(get_bool::get(Field::Persistent), Some(false));
    refuse_push(KEEP_ACROSS_BOOTS);
    assert_eq!(set(Field::Persistent, KIND_BOOL, &[1]), E_REFUSED);
    assert_eq!(get_bool::get(Field::Persistent), Some(false), "keeping shown as on");
    refuse_push(0);
}

#[test]
fn a_setting_the_kernel_is_not_told_of_is_never_refused() {
    refuse_push(TIMEZONE_OFFSET);
    assert_eq!(set(Field::ClockFormat24, KIND_BOOL, &[1]), E_OK);
    assert_eq!(get_bool::get(Field::ClockFormat24), Some(true));
    refuse_push(0);
}
