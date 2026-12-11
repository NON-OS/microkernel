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

//! depart and arrive at the offsets abi/engine.toml pins, and the calls
//! the codec refuses: an image of no bytes, a count of words that does not
//! carry its bytes, no model, a reserved field set, or no session.

use super::layout_check::{check, encoded, V::*};
use tide_abi::{image_words, Arrive, Arrived, Body, Image, Reader, WireError};

fn got<B: Body>(bytes: &[u8]) -> Result<B, WireError> {
    B::get(&mut Reader::new(bytes))
}

#[test]
fn the_bodies_sit_where_the_spec_puts_them() {
    let image = Image { n_bytes: 9, n_words: 3 };
    check("image_v1", &image, &[("n_bytes", N(9)), ("n_words", N(3))]);
    let arrive = Arrive { model: 4, n_bytes: 9, n_words: 3 };
    let at = [("model", N(4)), ("n_bytes", N(9)), ("n_words", N(3)), ("reserved", N(0))];
    check("arrive_v1", &arrive, &at);
    let arrived = Arrived { session: 0x1122, request: 0x3344 };
    check("arrived_v1", &arrived, &[("session", N(0x1122)), ("request", N(0x3344))]);
    assert_eq!((image.tails(), arrive.tails(), arrived.tails()), ([3, 0], [3, 0], [0, 0]));
    assert_eq!(got::<Image>(&encoded(&image)), Ok(image));
    assert_eq!(got::<Arrive>(&encoded(&arrive)), Ok(arrive));
    assert_eq!(got::<Arrived>(&encoded(&arrived)), Ok(arrived));
}

#[test]
fn an_image_is_carried_four_bytes_to_a_word() {
    let words: Vec<u32> = [0, 1, 4, 5, 8, u32::MAX].map(image_words).to_vec();
    assert_eq!(words, [0, 1, 1, 2, 2, 1 << 30]);
}

#[test]
fn calls_that_do_not_carry_their_image_are_refused() {
    let bad = Some(WireError::BadValue);
    for (n_bytes, n_words) in [(0, 0), (0, 1), (9, 2), (9, 4), (8, 3)] {
        assert_eq!(
            got::<Image>(&encoded(&Image { n_bytes, n_words })).err(),
            bad,
            "{n_bytes} {n_words}"
        );
        let arrive = Arrive { model: 1, n_bytes, n_words };
        assert_eq!(got::<Arrive>(&encoded(&arrive)).err(), bad, "{n_bytes} {n_words}");
    }
    assert_eq!(got::<Arrive>(&encoded(&Arrive { model: 0, n_bytes: 4, n_words: 1 })).err(), bad);
    let mut reserved = encoded(&Arrive { model: 1, n_bytes: 4, n_words: 1 });
    reserved[12] = 1;
    assert_eq!(got::<Arrive>(&reserved).err(), bad);
    assert_eq!(got::<Arrived>(&encoded(&Arrived { session: 0, request: 7 })).err(), bad);
    assert!(got::<Arrived>(&encoded(&Arrived { session: 7, request: 0 })).is_ok(), "no request");
}
