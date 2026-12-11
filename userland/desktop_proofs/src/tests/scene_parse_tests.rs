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

//! A scene request reads as `place` with a bounded label and four bounded
//! numbers, anything else is refused by name, and only a Terminal window is
//! answered at all.

use crate::shell_scene::ask::{ask, Refused};
use crate::shell_scene::parse::{parse, Rect, Refusal, Scene, LABEL_MAX, LINE_MAX};

#[test]
fn a_placement_reads() {
    let rect = Rect { x: 0, y: 28, w: 960, h: 1052 };
    assert_eq!(parse(b"place Image Viewer 0 28 960 1052"), Ok(Scene::Place(b"Image Viewer", rect)));
    let edge = Rect { x: 16_384, y: 0, w: 16_384, h: 1 };
    assert_eq!(parse(b"place Files 16384 0 16384 1"), Ok(Scene::Place(b"Files", edge)));
}

#[test]
fn malformed_requests_are_refused() {
    assert_eq!(parse(b""), Err(Refusal::Empty));
    assert_eq!(parse(&[b'a'; LINE_MAX + 1]), Err(Refusal::TooLong));
    assert_eq!(parse(b"place"), Err(Refusal::Verb));
    assert_eq!(parse(b"open Files"), Err(Refusal::Verb));
    assert_eq!(parse(b"opacity 80"), Err(Refusal::Verb));
    assert_eq!(parse(b"place  0 0 10 10"), Err(Refusal::Label));
    assert_eq!(parse(b"place  Files 0 0 10 10"), Err(Refusal::Label));
    assert_eq!(parse(b"place Fi\x07les 0 0 10 10"), Err(Refusal::Label));
    let long = [b"place ".as_slice(), &[b'a'; LABEL_MAX + 1], b" 0 0 10 10"].concat();
    assert_eq!(parse(&long), Err(Refusal::Label));
    assert_eq!(parse(b"place Files 0 0 0 10"), Err(Refusal::Number));
    assert_eq!(parse(b"place Files 0 0 10 0"), Err(Refusal::Number));
    assert_eq!(parse(b"place Files 0 0 16385 10"), Err(Refusal::Number));
    assert_eq!(parse(b"place Files 0 0 10"), Err(Refusal::Number));
    assert_eq!(parse(b"place 0 0 10 10"), Err(Refusal::Number));
    assert_eq!(parse(b"place Files 0 0 99999999 10"), Err(Refusal::Number));
    assert_eq!(parse(b"place Files -1 0 10 10"), Err(Refusal::Number));
}

#[test]
fn only_a_terminal_window_is_answered() {
    let line = b"place Files 0 28 960 1052";
    assert_eq!(ask(false, line), Err(Refused::NotTerminal));
    assert_eq!(
        ask(false, b"open Files"),
        Err(Refused::NotTerminal),
        "the sender is looked at first"
    );
    assert_eq!(ask(true, b"open Files"), Err(Refused::Line(Refusal::Verb)));
    assert_eq!(ask(true, line), parse(line).map_err(Refused::Line));
}
