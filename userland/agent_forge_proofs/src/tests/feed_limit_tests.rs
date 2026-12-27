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

//! Which agents of a run the feed gives a spend limit: the coder alone, and
//! only when its user lets it pay anyone.

use agent_forge::nevl::Feed;

use super::feed_loop_tests::feed;
use crate::project::{config, run, script, GOOD};

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn only_a_coder_allowed_to_pay_has_a_spend_limit() {
    let limits = |pay: bool| {
        let mut cfg = config(false);
        cfg.limit.set(agent_graph::Unit::Nox, 40);
        if pay {
            cfg.pay = vec![[0xA1; 20]];
        }
        let mut engine = script(&[GOOD]);
        let (outcome, dir) = run(&mut engine, &cfg);
        assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
        (feed(&dir).into_iter())
            .filter_map(|f| match f {
                Feed::Agent { role, spend_limit, .. } => Some((role, spend_limit)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(limits(true), [(0, 0), (1, 40), (2, 0), (3, 0)]);
    assert_eq!(limits(false), [(0, 0), (1, 0), (2, 0), (3, 0)]);
}
