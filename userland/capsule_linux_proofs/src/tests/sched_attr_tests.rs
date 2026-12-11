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

//! The struct sched_attr that sched_setattr reads and sched_getattr writes
//! (call/sched/attr_word.rs), held to the Linux layout and checks.

use crate::calls::sched_attr::{
    decode, encode, judge, size, Attr, Bad, KEEP_PARAMS, KEEP_POLICY, VER0, VER1,
};

fn raw(policy: u32, flags: u64, nice: i32, priority: u32, len: usize) -> Vec<u8> {
    let mut b = vec![0u8; len];
    b[..4].copy_from_slice(&(len as u32).to_le_bytes());
    b[4..8].copy_from_slice(&policy.to_le_bytes());
    b[8..16].copy_from_slice(&flags.to_le_bytes());
    b[16..20].copy_from_slice(&nice.to_le_bytes());
    b[20..24].copy_from_slice(&priority.to_le_bytes());
    b
}

fn attr(policy: u32, flags: u64, nice: i32, priority: u32) -> Attr {
    Attr { policy, flags, nice, priority }
}

#[test]
fn the_sizes_are_the_two_linux_published() {
    assert_eq!((VER0, VER1), (48, 56));
    assert_eq!(size(0), Ok(48));
    assert_eq!(size(56), Ok(56));
    assert_eq!(size(4096), Ok(4096));
    assert_eq!(size(47), Err(Bad::Big));
    assert_eq!(size(4097), Err(Bad::Big));
}

#[test]
fn the_fields_sit_where_linux_puts_them_and_nice_is_clamped() {
    assert_eq!(decode(&raw(3, 0x10, -7, 0, 48)), Ok(attr(3, 0x10, -7, 0)));
    assert_eq!(decode(&raw(0, 0, 40, 0, 56)).unwrap().nice, 19);
    assert_eq!(decode(&raw(0, 0, -40, 0, 56)).unwrap().nice, -20);
}

#[test]
fn bytes_past_the_known_struct_must_be_zero() {
    let mut b = raw(0, 0, 0, 0, 64);
    assert!(decode(&b).is_ok());
    b[60] = 1;
    assert_eq!(decode(&b), Err(Bad::Big));
}

#[test]
fn clamps_need_the_second_size_and_are_not_kept() {
    assert_eq!(decode(&raw(0, 0x20, 0, 0, 48)), Err(Bad::Invalid));
    let a = decode(&raw(0, 0x40, 0, 0, 56)).unwrap();
    assert_eq!(judge(&a, 0), Err(Bad::Unsupported));
}

#[test]
fn a_fair_policy_keeps_a_nice_value_no_lower_than_now() {
    assert_eq!(judge(&attr(0, 0, 5, 0), 0), Ok(Some(5)));
    assert_eq!(judge(&attr(3, 0, 0, 0), 0), Ok(Some(0)));
    assert_eq!(judge(&attr(5, 0, 19, 0), 4), Ok(Some(19)));
    assert_eq!(judge(&attr(0, 0, -1, 0), 0), Err(Bad::Privilege));
    assert_eq!(judge(&attr(0, KEEP_PARAMS, 10, 0), 0), Ok(None));
    assert_eq!(judge(&attr(0, KEEP_PARAMS, -5, 0), 0), Err(Bad::Privilege));
}

#[test]
fn real_time_and_deadline_need_privilege_and_bad_ones_are_invalid() {
    assert_eq!(judge(&attr(1, 0, 0, 1), 0), Err(Bad::Privilege));
    assert_eq!(judge(&attr(2, 0, 0, 99), 0), Err(Bad::Privilege));
    assert_eq!(judge(&attr(6, 0, 0, 0), 0), Err(Bad::Privilege));
    assert_eq!(judge(&attr(1, 0, 0, 0), 0), Err(Bad::Invalid));
    assert_eq!(judge(&attr(2, 0, 0, 100), 0), Err(Bad::Invalid));
    assert_eq!(judge(&attr(0, 0, 0, 1), 0), Err(Bad::Invalid));
    assert_eq!(judge(&attr(4, 0, 0, 0), 0), Err(Bad::Invalid));
    assert_eq!(judge(&attr(0, 0x80, 0, 0), 0), Err(Bad::Invalid));
}

#[test]
fn keep_policy_keeps_the_fair_one() {
    assert_eq!(judge(&attr(1, KEEP_POLICY, 2, 0), 0), Ok(Some(2)));
}

#[test]
fn getattr_writes_the_size_it_had_room_for_and_the_nice_value() {
    let (b, len) = encode(-3, 48);
    assert_eq!(len, 48);
    assert_eq!(u32::from_le_bytes(b[..4].try_into().unwrap()), 48);
    assert_eq!(i32::from_le_bytes(b[16..20].try_into().unwrap()), -3);
    assert!(b[4..16].iter().chain(&b[20..]).all(|x| *x == 0), "SCHED_OTHER, no flags");
    assert_eq!(encode(0, 4096).1, 56);
}
