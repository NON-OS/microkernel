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

//! The invitation's serial line: in a build without `invitation-line`, as
//! every release is, a one-time link makes no line and the window's model
//! holds none; with it, one line naming the link and nothing more, its
//! control bytes gone.

use crate::fixture::{event, ready};
use crate::model::dev_line::invitation_line;

fn invitation(link: &str) -> String {
    format!(r#"{{"type":"invitation","connLinkInvitation":{{"connFullLink":"{link}"}}}}"#)
}

const LINK: &str = "https://simplex.chat/invitation#/?v=2-7&smp=smp%3A%2F%2Fk%40h";

#[cfg(not(feature = "invitation-line"))]
#[test]
fn a_build_without_the_feature_makes_no_line() {
    assert_eq!(invitation_line(LINK), None);
    let mut m = ready();
    assert!(m.apply(event(&invitation(LINK))));
    assert!(m.panel.is_some(), "the link is still shown on screen");
    assert!(m.serial.is_empty());
}

#[cfg(feature = "invitation-line")]
#[test]
fn a_development_build_says_the_link_on_one_line() {
    let line = format!("[SIMPLEX] invitation: {LINK}");
    assert_eq!(invitation_line(LINK).as_deref(), Some(line.as_str()));
    let mut m = ready();
    assert!(m.apply(event(&invitation(LINK))));
    assert_eq!(m.serial, [line]);
    let held = invitation_line("a\nb\u{1b}[2J").unwrap();
    assert!(!held.chars().any(char::is_control), "{held:?}");
}
