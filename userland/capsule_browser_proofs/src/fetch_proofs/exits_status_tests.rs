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

//! The count of exits net.socks5 walked away from, read from its status
//! answer and said on the status line.

use crate::browser::net::mixnet::status::{read, Progress};
use crate::browser::net::mixnet::{still, Heard, Network};

#[test]
fn net_socks5_says_how_many_exits_it_walked_away_from() {
    let p = read(&[3, 1, 0, 3, 3, 4]).expect("six bytes");
    assert_eq!((p.step, p.silent), (3, Some(4)));
    assert_eq!(read(&[3, 1, 0, 5, 5]).map(|p| p.silent), Some(None), "net.anon gives five");
    assert_eq!(read(&[3, 1, 0, 3, 3, 4, 0]), None);
    let trying = Heard::Known(Progress {
        ready: false,
        step: 3,
        steps: 3,
        silent: Some(3),
        unavailable: None,
    });
    assert_eq!(
        still(Network::Nym, Some(trying)).as_deref(),
        Some("Nym: exit did not answer, trying another (3)")
    );
}
