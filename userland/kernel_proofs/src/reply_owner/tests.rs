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

use super::endpoint::ServiceEndpoint;
use super::take::take_if_owned;

const REPLY: &str = "endpoint.test.attack.reply";

fn adopted(pid: u32) -> ServiceEndpoint {
    ServiceEndpoint::new(REPLY, 4955, pid, 0)
}

#[test]
fn the_owner_gives_its_reply_endpoint_back() {
    let mut eps = vec![ServiceEndpoint::new("test.attack", 4954, 7, 0), adopted(7)];
    assert!(take_if_owned(&mut eps, REPLY, 7));
    assert_eq!(eps.len(), 1);
    assert_eq!(eps[0].name, "test.attack");
}

/// The boot that showed it: pid 7 exits, a relaunch takes the name and
/// adopts it as pid 8, then pid the tables of 7 are freed and its names released
/// a second time. The relaunch keeps its endpoint (and so its inbox).
#[test]
fn a_late_release_leaves_a_relaunchs_endpoint() {
    let mut eps = vec![adopted(7)];
    assert!(take_if_owned(&mut eps, REPLY, 7));
    eps.push(adopted(8));
    assert!(!take_if_owned(&mut eps, REPLY, 7));
    assert_eq!(eps.len(), 1);
    assert_eq!(eps[0].pid, 8);
    // Kept whole: its port, the capabilities it asks for and its holder.
    assert_eq!((eps[0].port, eps[0].caps_required, eps[0].held_to.as_deref()), (4955, 0, None));
}

/// A relaunch between registering the name (pid 0) and adopting it.
#[test]
fn a_release_leaves_a_name_registered_but_not_yet_adopted() {
    let mut eps = vec![adopted(0)];
    assert!(!take_if_owned(&mut eps, REPLY, 7));
    assert_eq!(eps.len(), 1);
}

/// A spawn that failed before it had a pid gives back its own unowned name.
#[test]
fn a_failed_spawn_gives_back_its_unowned_name() {
    let mut eps = vec![adopted(0)];
    assert!(take_if_owned(&mut eps, REPLY, 0));
    assert!(eps.is_empty());
}

#[test]
fn a_name_already_released_is_left_alone() {
    let mut eps = vec![ServiceEndpoint::new("other", 1, 7, 0)];
    assert!(!take_if_owned(&mut eps, REPLY, 7));
    assert_eq!(eps.len(), 1);
}
