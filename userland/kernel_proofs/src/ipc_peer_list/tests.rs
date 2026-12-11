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

use super::rule::{admits, covers, listless_admitted};

#[test]
fn an_entry_covers_its_name_or_its_root_and_below() {
    assert!(covers("net.nym", "net.nym"));
    assert!(!covers("net.nym", "net.tcp"), "the City's case: net.nym is not net.tcp");
    assert!(!covers("net.nym", "net.nym.1"), "an exact entry is exact");
    assert!(covers("net.*", "net.tcp") && covers("net.*", "net.dhcp.client"));
    assert!(covers("net.*", "net"), "the root itself");
    assert!(!covers("net.*", "network"), "a prefix that is not a root");
    assert!(!covers("net.*", "vfs_pool"));
    assert!(covers("app.*", "app.browser.1"), "an instance below its root");
    assert!(!covers("a*", "ab"), "only .* is a wildcard");
}

#[test]
fn a_list_admits_what_one_entry_covers() {
    let city = ["net.nym", "vfs_pool"];
    assert!(admits(&city, "net.nym") && admits(&city, "vfs_pool"));
    assert!(!admits(&city, "net.tcp") && !admits(&city, "net.raw"));
    let none: [&str; 0] = [];
    assert!(!admits(&none, "vfs_pool"), "an empty list reaches nothing");
}

#[test]
fn only_a_development_kernel_spawns_a_manifest_without_a_list() {
    assert!(listless_admitted(true));
    assert!(!listless_admitted(false));
}
