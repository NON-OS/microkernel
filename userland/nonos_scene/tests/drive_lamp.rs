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

use nonos_scene::drive::{Drive, Totals};

#[test]
fn a_lamp_holds_then_goes_out() {
    let mut d = Drive::new();
    d.sample(Totals { at_ms: 0, ..Default::default() });
    let i = d.sample(Totals { net_in: 5, at_ms: 250, ..Default::default() });
    assert_eq!(i.lamps[0], 1.0);
    let i = d.sample(Totals { net_in: 5, at_ms: 9_000, ..Default::default() });
    assert_eq!(i.lamps[0], 1.0);
    let i = d.sample(Totals { net_in: 5, at_ms: 11_000, ..Default::default() });
    assert_eq!(i.lamps[0], 0.0);
}
