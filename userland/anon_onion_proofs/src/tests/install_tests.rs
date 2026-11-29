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

//! A refresh fetching a consensus no newer than the one in hand: refused
//! before anything is touched (manager/dir_install.rs). A newer one installs.

use crate::manager::dir_install::install;
use crate::manager::Bootstrap;

use super::exit_net::T0;
use super::install_net::{doc, refreshing};

#[test]
fn an_equal_or_older_consensus_on_a_refresh_changes_nothing_and_asks_for_nothing() {
    for valid_after in [T0, T0 - 3600] {
        let mut n = refreshing();
        let d = doc(&n, valid_after);
        install(&mut n.state, d, n.now);
        assert_eq!((n.state.entries.len(), n.state.micro.len(), n.state.missing), (3, 1, 1));
        assert_eq!(n.state.micro[0].0, [7; 32], "the microdescriptor kept");
        assert!(
            n.state.next.is_none() && !n.state.refreshing && n.state.bootstrap == Bootstrap::Ready
        );
        assert_eq!(n.state.retry_after, n.now + 300);
    }
}

#[test]
fn a_newer_consensus_on_a_refresh_is_installed() {
    let mut n = refreshing();
    let d = doc(&n, T0 + 3600);
    install(&mut n.state, d, n.now);
    assert!(
        n.state.entries.len() == 4
            && n.state.next.as_ref().is_some_and(|c| c.valid_after == T0 + 3600)
    );
    assert!(n.state.bootstrap == Bootstrap::Joining);
}
