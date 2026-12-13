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

//! The bounds of a MkMprotect call, in the order Linux answers them
//! (protect_rule.rs call_pages).

use super::super::consts::{
    MAX_MMAP_SIZE, PAGE_SIZE, PROT_EXEC, PROT_READ, PROT_WRITE, USER_SPACE_MAX,
};
use super::super::protect_rule::{call_pages, Refusal};

const AT: u64 = 0x4000_0000;
const R: u32 = PROT_READ;
const PG: usize = PAGE_SIZE;

#[test]
fn an_unaligned_address_is_einval_before_anything_else() {
    assert_eq!(call_pages(AT + 1, PG, R), Err(Refusal::Inval));
    assert_eq!(call_pages(AT + 1, 0, R), Err(Refusal::Inval), "even with no length");
    assert_eq!(call_pages(AT + 1, usize::MAX, 0x80), Err(Refusal::Inval));
}

#[test]
fn a_length_of_zero_answers_zero_whatever_the_protection() {
    assert_eq!(call_pages(AT, 0, R), Ok(None));
    assert_eq!(call_pages(AT, 0, PROT_WRITE | PROT_EXEC), Ok(None), "as Linux, len first");
    assert_eq!(call_pages(u64::MAX & !0xFFF, 0, R), Ok(None));
}

#[test]
fn a_length_that_wraps_is_enomem_before_the_protection() {
    assert_eq!(call_pages(AT, usize::MAX, R), Err(Refusal::NoMem), "rounds past the end");
    assert_eq!(call_pages(AT, usize::MAX - 100, 0x80), Err(Refusal::NoMem));
    assert_eq!(call_pages(u64::MAX & !0xFFF, 2 * PG, R), Err(Refusal::NoMem), "end wraps");
}

#[test]
fn the_protection_then_the_bound_are_einval() {
    assert_eq!(call_pages(AT, PG, PROT_WRITE | PROT_EXEC), Err(Refusal::Inval));
    assert_eq!(call_pages(AT, PG, 0x8), Err(Refusal::Inval), "PROT_SEM is not taken");
    assert_eq!(call_pages(AT, MAX_MMAP_SIZE + 1, R), Err(Refusal::Inval), "past the MkMmap bound");
    assert_eq!(call_pages(AT, MAX_MMAP_SIZE, R), Ok(Some((AT, (MAX_MMAP_SIZE / PG) as u64))));
}

#[test]
fn outside_user_space_is_enomem() {
    let top = USER_SPACE_MAX + 1;
    assert_eq!(call_pages(top, PG, R), Err(Refusal::NoMem), "the first page past it");
    assert_eq!(call_pages(top - PG as u64, 2 * PG, R), Err(Refusal::NoMem), "across the end");
    assert_eq!(call_pages(top - PG as u64, PG, R), Ok(Some((top - PG as u64, 1))), "the last");
    assert_eq!(call_pages(0xFFFF_8000_0010_0000, PG, R), Err(Refusal::NoMem), "kernel half");
}

#[test]
fn the_length_is_rounded_up_to_whole_pages() {
    assert_eq!(call_pages(AT, 1, R), Ok(Some((AT, 1))));
    assert_eq!(call_pages(AT, PG + 1, PROT_READ | PROT_EXEC), Ok(Some((AT, 2))));
    assert_eq!(call_pages(AT, 3 * PG, 0), Ok(Some((AT, 3))));
}

#[test]
fn a_bit_past_the_low_32_is_an_unknown_bit_not_cut_off() {
    let call = include_str!("../../../../src/syscall/microkernel/memory/mprotect.rs");
    assert!(call.contains("pub fn sys_mprotect(addr: u64, length: usize, prot: u64) -> i64 {"));
    assert!(call.contains("let prot = u32::try_from(prot).unwrap_or(u32::MAX);"));
    assert_eq!(call_pages(AT, PG, u32::MAX), Err(Refusal::Inval));
    assert_eq!(call_pages(AT, 0, u32::MAX), Ok(None), "after the length, as any unknown bit");
}
