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

//! A .onion name lives inside Tor alone: net.dns answers NXDOMAIN for one
//! without a query on the wire, in any case and with the root's dot, and
//! asks upstream for every other name as before.

use crate::protocol::{E_NXDOMAIN, E_OK};
use crate::upstream::{answer, fresh, queries, resolve_a, script, Datagram};

const ONION: &str = "mforujillfk4w5h2zqgxdzendn3qb2zes4r2h57ownojshhmtcdzgdyd.onion";

#[test]
fn an_onion_name_is_nxdomain_with_no_query_sent() {
    let _g = fresh();
    script(|q| vec![Datagram::from_server(answer(q, [10, 0, 0, 1], 60))]);
    for n in [ONION, "x.ONION", "a.b.Onion.", "onion"] {
        assert_eq!(resolve_a(n), (E_NXDOMAIN, None), "{n}");
    }
    assert_eq!(queries(), 0, "a query left for an onion name");
}

#[test]
fn a_name_that_only_looks_like_onion_is_asked() {
    let _g = fresh();
    script(|q| vec![Datagram::from_server(answer(q, [10, 0, 0, 1], 60))]);
    for n in ["onion.example", "xonion", "my-onion.net"] {
        assert_eq!(resolve_a(n), (E_OK, Some([10, 0, 0, 1])), "{n}");
    }
    assert!(queries() >= 1);
}
