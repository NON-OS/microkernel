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
//! The lab card's rules, run: who reaches it, the location pins, the location
//! a lab profile names, and the spawn and rows a lab build adds.

use super::held::cards::callers;
use super::nics::{Link, NICS};

mod location;
mod spawn;
mod stack;

const ROOT: &str = "../..";

fn read(rel: &str) -> String {
    std::fs::read_to_string(format!("{ROOT}/{rel}")).unwrap()
}

#[test]
fn the_lab_card_answers_net_raw_alone_and_net_raw_no_other_card() {
    assert_eq!(callers(Link::Lab), &["net.raw"]);
    for link in [Link::Wired, Link::Wifi] {
        assert!(!callers(link).contains(&"net.raw"), "net.raw reaches a stack card");
    }
    let labs: Vec<&str> = NICS.iter().filter(|(_, l)| *l == Link::Lab).map(|(n, _)| *n).collect();
    assert_eq!(labs, ["driver.virtio_net1"]);
    // Through the kernel's lookup by name, as a send is checked.
    assert_eq!(super::held::card("driver.virtio_net1"), Some(&["net.raw"][..]));
    for (card, link) in NICS.iter().filter(|(_, l)| *l != Link::Lab) {
        let callers = super::held::card(card).expect("held");
        assert!(
            !callers.contains(&"net.raw"),
            "{card} ({:?}) answers net.raw",
            *link == Link::Wifi
        );
    }
}
