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

//! The lab, read from its settings and from a spawn's arguments.

use crate::lab::{addr, net, parse as lab, MAX_NETS};

#[test]
fn the_lab_is_an_address_inside_its_own_networks_and_nothing_less() {
    assert_eq!(addr("10.9.0.2"), Some([10, 9, 0, 2]));
    for bad in [
        "",
        "10.9.0",
        "10.9.0.2.1",
        "10.9.0.256",
        "10.9.0.-1",
        "10.9.0.2 ",
        "a.b.c.d",
        "10.9.0.0002",
    ] {
        assert_eq!(addr(bad), None, "{bad:?}");
    }
    assert!(net("10.9.0.0/24").is_some());
    for bad in ["10.9.0.0", "10.9.0.0/", "10.9.0.0/33", "10.9.0.0/0", "10.9.0.1/24", "10.9.0.0/2a"]
    {
        assert!(net(bad).is_none(), "{bad:?}");
    }
    let c = lab(Some("10.9.0.2"), Some("10.9.0.0/24,192.168.77.0/24")).expect("a lab");
    assert_eq!((c.addr, c.count), ([10, 9, 0, 2], 2));
    assert!(lab(Some("10.8.0.2"), Some("10.9.0.0/24")).is_none(), "the card outside its networks");
    assert!(lab(None, Some("10.9.0.0/24")).is_none() && lab(Some("10.9.0.2"), None).is_none());
    assert!(lab(Some("10.9.0.2"), Some("")).is_none());
    let five = (0..=MAX_NETS).map(|i| format!("10.{i}.0.0/16")).collect::<Vec<_>>().join(",");
    assert!(lab(Some("10.0.0.2"), Some(&five)).is_none(), "more networks than kept");
    assert_eq!(crate::lab::from_args(b"10.9.0.2\x0010.9.0.0/24\x00"), Some(c_one()));
    assert_eq!(
        crate::lab::from_args(b"10.9.0.2\x0010.9.0.0/24"),
        Some(c_one()),
        "with or without the last NUL"
    );
    for bad in [
        &b""[..],
        b"10.9.0.2",
        b"10.9.0.2\x00",
        b"10.9.0.2\x0010.9.0.0/24\x00x",
        b"\xff\x0010.9.0.0/24",
    ] {
        assert_eq!(crate::lab::from_args(bad), None, "{bad:?}");
    }
}

fn c_one() -> crate::lab::Config {
    lab(Some("10.9.0.2"), Some("10.9.0.0/24")).unwrap()
}
