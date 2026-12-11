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
//! The furniture of the street: vending machines stand only on plot edges that
//! face a street, vents only in the street and never in a junction, and a
//! vent breathes harder as the load of the machine rises.

use city_neon::furniture::{furniture, vendor_at, vent_at};
use city_neon::gbuf::Gbuf;
use city_neon::ground::street;
use city_neon::iso::{View, TILE};

#[test]
fn machines_stand_by_the_street_and_vents_lie_in_it() {
    let (mut vendors, mut vents) = (0, 0);
    for tx in -40..40 {
        for ty in -40..40 {
            if let Some((u, v)) = vendor_at(tx, ty) {
                vendors += 1;
                assert!(!street(tx, ty));
                assert!(street(tx + 1, ty) || street(tx, ty + 1), "({tx}, {ty}) faces a street");
                assert!(
                    (tx * TILE..tx * TILE + TILE).contains(&u)
                        && (ty * TILE..ty * TILE + TILE).contains(&v)
                );
            }
            if vent_at(tx, ty).is_some() {
                vents += 1;
                assert!(
                    street(tx, ty)
                        && !(street(tx + 1, ty)
                            && street(tx, ty + 1)
                            && tx.rem_euclid(8) == 7
                            && ty.rem_euclid(8) == 7)
                );
            }
        }
    }
    assert!(vendors > 20 && vents > 20, "{vendors} vendors, {vents} vents");
}

#[test]
fn a_vent_breathes_harder_under_load() {
    let tile = (0..64)
        .flat_map(|x| (0..64).map(move |y| (x, y)))
        .find(|&(x, y)| vent_at(x, y).is_some())
        .unwrap();
    let steam = |load: u16| {
        let mut g = Gbuf::new(120, 120);
        let (u, v) = vent_at(tile.0, tile.1).unwrap();
        let view = View::centred(u, v, (60, 90), 0);
        furniture(&mut g, &view, &[tile], load, 5_000);
        g.emit.iter().filter(|&&e| e != 0).count()
    };
    assert!(steam(900) > steam(0), "more puffs at nine tenths than at rest");
}
