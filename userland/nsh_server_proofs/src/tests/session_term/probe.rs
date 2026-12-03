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

//! A terminal that never answers the encoding probe is drawn in ASCII.

use super::super::session_shell::Bare;
use super::screen;
use super::wired::Wired;

#[test]
fn without_an_answer_to_the_probe_the_prompt_is_ascii() {
    let mut w = Wired::new();
    w.run.now += 1_000;
    let mut steps = Vec::new();
    w.term.tick(w.run.now, &mut Bare, &mut steps);
    w.send(steps);
    let drawn = w.drawn();
    let (shown, stray) = screen(&drawn);
    assert_eq!(
        shown[shown.len() - 2..],
        [".- ek@nonos".to_string(), "'-$".to_string()],
        "{shown:?}"
    );
    assert!(stray.is_empty(), "{stray:?}");
    let after_probe = drawn.windows(4).position(|x| x == b"\x1b[6n").expect("probe") + 4;
    assert!(drawn[after_probe..].is_ascii(), "ASCII from the probe on");
}
