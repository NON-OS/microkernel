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

//! The tree of listings published on this machine and of the developer keys
//! the person trusts, /nonos/marketplace/local: only the market service on
//! its manifest port reaches it, and walks from outside leave it out. The
//! catalogue an operator drops beside it stays open to every reader.

use super::owned::{owns, tree_of};
use crate::vfs_store::owned::hidden;

const MARKET: u32 = 60;
const STRANGER: u32 = 61;
const SHELL: u32 = 62;

/// The registry as a booted system holds it.
fn registry(name: &[u8]) -> Option<(u32, u32)> {
    match name {
        b"market.index" => Some((MARKET, 4106)),
        b"desktop_shell" => Some((SHELL, 4410)),
        b"tool.sd" => Some((STRANGER, 4822)),
        _ => None,
    }
}

const KEPT: [&str; 3] = [
    "/nonos/marketplace/local",
    "/nonos/marketplace/local/keys",
    "/nonos/marketplace/local/community.hello.bin",
];

#[test]
fn only_the_market_reaches_its_local_tree() {
    for path in KEPT {
        let tree = tree_of(path).expect("an owned tree");
        assert_eq!(tree.path, "/nonos/marketplace/local", "{path}");
        assert!(owns(tree, MARKET, registry), "{path}");
        for other in [STRANGER, SHELL, 0] {
            assert!(!owns(tree, other, registry), "{path} by {other}");
        }
        assert!(hidden(path), "{path} is left out of walks from outside");
    }
}

#[test]
fn the_market_name_on_another_port_does_not_own_it() {
    let tree = tree_of(KEPT[1]).expect("an owned tree");
    let squatter = |name: &[u8]| (name == b"market.index").then_some((STRANGER, 4822));
    assert!(!owns(tree, STRANGER, squatter));
}

#[test]
fn the_operator_catalogue_and_near_names_stay_open() {
    for path in ["/nonos/marketplace/index.bin", "/nonos/marketplace/localx", "/nonos/marketplace"]
    {
        assert!(tree_of(path).is_none(), "{path}");
    }
}
