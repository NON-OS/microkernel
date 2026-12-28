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

//! K.5: MkAppLaunch admits a capsule SERVES lists for its own listing alone,
//! so the window starts its core and nothing else; AppInstall and the shell
//! launch any listing, as before. MkAppInstallStatus reads by the same
//! rule, so the window reads where its own core's install stands alone.

use super::app_install_read::may_read;
use super::app_launch_rule::{admit_launch, Launch::*};
use super::common::owner;
use super::serve_rule::serves::{LISTINGS, SERVES};

const CORE: &str = "linux.kali.nonos-simplex-core";

#[test]
fn a_served_capsule_launches_its_own_listing_alone() {
    let window = owner(&["app.simplex", "endpoint.app.simplex.reply"]);
    assert_eq!(admit_launch(false, &window, CORE, LISTINGS), Served);
    for other in ["linux.jq", "linux.kali.nonos-simplex-chat", "linux.kali.nonos-simplex-core2", ""]
    {
        assert_eq!(admit_launch(false, &window, other, LISTINGS), Refused, "{other}");
    }
    for mine in [&[][..], &["app.simplex.1"], &["app.terminal"], &["app.linux.run.net"]] {
        assert_eq!(admit_launch(false, owner(mine), CORE, LISTINGS), Refused, "{mine:?}");
    }
    for listing in [CORE, "linux.jq"] {
        assert_eq!(admit_launch(true, owner(&[]), listing, LISTINGS), Free, "{listing}");
        assert_eq!(admit_launch(true, &window, listing, LISTINGS), Free, "{listing}");
    }
}

#[test]
fn each_served_capsule_launches_one_listing() {
    let served: Vec<&str> = SERVES.iter().map(|&(capsule, _)| capsule).collect();
    let launched: Vec<&str> = LISTINGS.iter().map(|&(capsule, _)| capsule).collect();
    assert_eq!(launched, served, "a capsule launches without a pairing, or twice");
    assert!(LISTINGS.iter().all(|&(_, listing)| listing.starts_with("linux.")));
}

/// The scan stops at the first owned pair, asking `owns` no further, and a
/// pair whose capsule the caller does not own never admits.
#[test]
fn the_scan_stops_at_the_first_owned_listing() {
    use core::cell::Cell;
    let asked = Cell::new(0);
    let owns = |c: &str| {
        asked.set(asked.get() + 1);
        c == "a"
    };
    let list = [("a", "x"), ("a", "y"), ("b", "x")];
    assert_eq!(admit_launch(false, owns, "x", &list), Served);
    assert_eq!(asked.get(), 1);
    asked.set(0);
    assert_eq!(admit_launch(false, owns, "z", &list), Refused);
    assert_eq!(asked.get(), 3);
    assert_eq!(admit_launch(false, |c: &str| c == "b", "y", &list), Refused);
    assert_eq!(admit_launch(false, |_: &str| true, "x", &[]), Refused);
}

/// The window reads its core's install and no other; AppInstall reads any;
/// a caller that owns nothing SERVES lists reads none.
#[test]
fn a_served_capsule_reads_its_own_install_alone() {
    let window = owner(&["app.simplex", "endpoint.app.simplex.reply"]);
    assert!(may_read(false, &window, CORE, LISTINGS));
    for other in ["linux.jq", "linux.kali.nonos-simplex-chat", "linux.kali.nonos-simplex-core2", ""]
    {
        assert!(!may_read(false, &window, other, LISTINGS), "{other}");
        assert!(may_read(true, owner(&[]), other, LISTINGS), "{other}");
    }
    for mine in [&[][..], &["app.simplex.1"], &["app.terminal"], &["simplex.core"]] {
        assert!(!may_read(false, owner(mine), CORE, LISTINGS), "{mine:?}");
    }
}
