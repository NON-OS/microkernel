// NONOS Operating System (AGPL-3.0-or-later)
//! The wider bound a trackpad is read with, met and passed by one: the walk
//! of every other descriptor refuses what it takes.

use super::build::{app, input};
use crate::descriptors::report::{parse, parse_trackpad};

#[test]
fn a_report_of_2048_bytes_is_read_for_a_trackpad_alone_and_no_bit_more() {
    let whole = app(&[&input(8, 2048)]);
    assert_eq!(parse_trackpad(&whole).expect("a trackpad").longest, 2048);
    assert!(parse(&whole).is_err(), "the bound of the others");
    assert!(parse_trackpad(&app(&[&input(8, 2049)])).is_err());
    assert!(parse_trackpad(&app(&[&input(8, 2048), &input(1, 1)])).is_err());
    assert!(parse_trackpad(&app(&[&input(1, 16385)])).is_err(), "too many fields");
}
