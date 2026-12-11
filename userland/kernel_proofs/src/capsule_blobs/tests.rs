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

//! `span` on every shape a link can leave: a blob inside the section, at
//! either edge, filling it, reversed, empty, partly or wholly outside, and a
//! section whose own bounds are reversed.

use super::span::{span, BlobFault};

const LO: usize = 0x1000;
const HI: usize = 0x5000;

#[test]
fn a_blob_inside_the_section_is_its_length() {
    assert_eq!(span(0x2000, 0x2010, LO, HI), Ok(0x10));
    assert_eq!(span(LO, LO + 1, LO, HI), Ok(1), "at the start");
    assert_eq!(span(HI - 1, HI, LO, HI), Ok(1), "at the end");
    assert_eq!(span(LO, HI, LO, HI), Ok(HI - LO), "the whole section");
}

#[test]
fn a_reversed_blob_is_refused_before_its_place_is_read() {
    assert_eq!(span(0x2010, 0x2000, LO, HI), Err(BlobFault::Reversed));
    assert_eq!(span(HI + 8, 0, LO, HI), Err(BlobFault::Reversed), "and outside too");
}

#[test]
fn an_empty_blob_is_refused() {
    assert_eq!(span(0x2000, 0x2000, LO, HI), Err(BlobFault::Empty));
    assert_eq!(span(LO, LO, LO, HI), Err(BlobFault::Empty));
}

#[test]
fn any_byte_outside_the_section_is_refused() {
    assert_eq!(span(LO - 1, LO + 4, LO, HI), Err(BlobFault::Outside), "starts before");
    assert_eq!(span(HI - 4, HI + 1, LO, HI), Err(BlobFault::Outside), "ends after");
    assert_eq!(span(0, 0x10, LO, HI), Err(BlobFault::Outside), "wholly before");
    assert_eq!(span(HI, HI + 0x10, LO, HI), Err(BlobFault::Outside), "wholly after");
    assert_eq!(span(0, usize::MAX, LO, HI), Err(BlobFault::Outside), "the whole space");
}

#[test]
fn a_section_with_reversed_bounds_holds_nothing() {
    assert_eq!(span(0x2000, 0x2010, HI, LO), Err(BlobFault::Outside));
    assert_eq!(span(LO, LO, LO, LO), Err(BlobFault::Empty), "an empty section");
}

#[test]
fn the_check_runs_in_const_context() {
    const LEN: Result<usize, BlobFault> = span(0x2000, 0x2400, LO, HI);
    assert_eq!(LEN, Ok(0x400));
}
