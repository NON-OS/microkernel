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

//! ADR 0004, rule 3: every sender that is not a launcher draws on one bucket
//! of `LOAD_BUDGET` bytes; a load it cannot pay for is EAGAIN, before any vfs
//! call when the bucket holds less than any load costs, before any read when
//! the four lengths, each plus one byte, do not fit.

use crate::clients::vfs;
use crate::fixtures::{put_artifacts, NAME};
use crate::frame::reply;
use crate::gate_load::{left_at, load, open, put_elf, served, MIB};
use crate::mounts::clock::set_ms;
use crate::protocol::EAGAIN;
use crate::server::load_budget::{LoadBudget, LOAD_BUDGET};

#[test]
fn with_the_budget_spent_a_load_is_eagain_with_no_vfs_call_at_all() {
    set_ms(5_000);
    let mut budget = left_at(5_000, 0);
    put_artifacts(NAME, None);
    assert_eq!(load(open(77), &mut budget), reply(EAGAIN, &[]));
    assert!(vfs::lookups().is_empty() && vfs::reads().is_empty(), "vfs was asked");
    set_ms(6_000);
    assert_eq!(load(open(77), &mut budget), served(), "a second later the bucket is full");
}

// Four empty files cost 4: with less than that left, no lengths are asked.
#[test]
fn with_less_left_than_any_load_costs_a_load_is_eagain_before_any_lookup() {
    set_ms(5_000);
    put_artifacts(NAME, None);
    assert_eq!(load(open(77), &mut left_at(5_000, 3)), reply(EAGAIN, &[]));
    assert!(vfs::lookups().is_empty(), "lengths asked with 3 bytes left");
    assert_eq!(load(open(77), &mut left_at(5_000, 4)), reply(EAGAIN, &[]));
    assert_eq!(vfs::lookups().len(), 4, "4 left: the lengths are asked");
}

#[test]
fn a_load_whose_lengths_do_not_fit_the_rest_is_eagain_before_any_read() {
    set_ms(5_000);
    let mut budget = left_at(5_000, 100);
    put_elf(200);
    assert_eq!(load(open(77), &mut budget), reply(EAGAIN, &[]));
    assert_eq!(vfs::lookups().len(), 4, "the lengths, asked");
    assert!(vfs::reads().is_empty(), "read past the budget");
    put_artifacts(NAME, None);
    assert_eq!(load(open(77), &mut budget), served(), "44 bytes still fit");
}

// The fixture files hold 40 bytes; each read may take one byte more, so 44.
#[test]
fn a_load_is_charged_one_byte_past_each_length() {
    set_ms(5_000);
    put_artifacts(NAME, None);
    assert_eq!(load(open(77), &mut left_at(5_000, 43)), reply(EAGAIN, &[]));
    assert!(vfs::reads().is_empty(), "read with 43 left");
    let mut budget = left_at(5_000, 44);
    assert_eq!(load(open(77), &mut budget), served());
    assert_eq!(budget.left(5_000), 0);
}

#[test]
fn loads_of_16_mib_from_64_senders_read_at_most_32_mib_at_once() {
    let mut budget = LoadBudget::new();
    set_ms(9_000);
    put_elf(16 * MIB);
    let answers: Vec<_> = (100..164).map(|pid| load(open(pid), &mut budget)).collect();
    assert!(vfs::bytes_read() <= LOAD_BUDGET, "{} bytes read", vfs::bytes_read());
    assert_eq!(answers.iter().filter(|a| **a == served()).count(), 1);
    assert!(answers[1..].iter().all(|a| *a == reply(EAGAIN, &[])));
    set_ms(10_000);
    assert_eq!(load(open(164), &mut budget), served(), "one more a second later");
}

#[test]
fn loads_of_12_mib_from_three_senders_at_once_serve_exactly_two() {
    let mut budget = LoadBudget::new();
    set_ms(9_000);
    put_elf(12 * MIB);
    let answers: Vec<_> = (100..103).map(|pid| load(open(pid), &mut budget)).collect();
    assert_eq!(answers, [served(), served(), reply(EAGAIN, &[])]);
    assert!(vfs::bytes_read() <= LOAD_BUDGET, "{} bytes read", vfs::bytes_read());
}
