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

//! The Accessibility page over a restart: a change made in Settings, through
//! the real store, its record and its restore, then the shell's replay, is
//! read by the compositor as the very values it took live.

use nonos_libc::set_uptime_ms;
use nonos_policy_proto::display_access::{ACCESS_FIELDS, FILTERS, MAG_STEPS};
use nonos_policy_proto::Field;
use policy_proofs::keep::{on_disk, tick};
use policy_proofs::restore::{put_back, set_settled};
use policy_proofs::store::{defaults, get_u8, set_bool, set_u8, state::STORE};

use super::compositor::access_rule::{self, encode, parse, Access};
use super::shell_keep::display_keep::{body, FIELDS};
use super::shell_keep::display_told::Replay;
use crate::settings::access::keep::kept;
use crate::settings::access::knobs::{self, AccessPage, Knobs, OUTPUTS};
use crate::settings::access::wire;

/// Every choice the page can show.
fn choices() -> Vec<Knobs> {
    let mut all = Vec::new();
    for filter in 0..knobs::FILTERS {
        for magnify in knobs::MAG_STEPS {
            for bits in 0..4 {
                all.push(Knobs { filter, contrast: bits & 1, magnify, follow: bits >> 1 });
            }
        }
    }
    all
}

/// What the compositor holds once the shell has replayed the store.
fn replayed() -> [Access; 4] {
    let (mut held, mut told) = ([Access::default(); 4], Replay::default());
    told.compositor(9);
    for (i, &f) in FIELDS.iter().enumerate().skip(5) {
        let v = told.due(i, get_u8::get(f)).expect("told nothing yet");
        let (b, len) = body(i, v).expect("a body");
        let (out, a) = parse(&b[..len], 4).expect("a body the compositor takes");
        held[out] = a;
        told.told(i, v);
        assert_eq!(told.due(i, get_u8::get(f)), None, "sent once");
    }
    held
}

#[test]
fn every_choice_on_every_display_is_there_after_a_restart() {
    let all = choices();
    let mut now = 0;
    for at in 0..all.len() {
        *STORE.lock() = defaults::store();
        set_settled(true);
        assert!(set_bool::set(Field::Persistent, true));
        let mut live = [Access::default(); 4];
        for output in 0..OUTPUTS {
            let knobs = all[(at + output as usize * 37) % all.len()];
            let page = AccessPage { output, knobs, read: true };
            let (out, a) = parse(&wire::body(output, &knobs), 4).expect("taken live");
            assert_eq!(wire::knobs(&encode(&a)), Some(knobs), "shown as chosen");
            live[out] = a;
            let (field, v) = kept(&page).expect("kept");
            assert!(set_u8::set(field, v), "{knobs:?}");
        }
        for _ in 0..4 {
            now += 5_000;
            set_uptime_ms(now);
            tick();
        }
        let disk = on_disk().expect("a record");
        *STORE.lock() = defaults::store();
        assert_eq!(replayed(), [Access::default(); 4], "nothing kept yet");
        put_back(&disk);
        assert_eq!(replayed(), live, "choice {at}");
    }
}

#[test]
fn a_page_not_read_from_the_display_keeps_nothing() {
    let page = AccessPage::default();
    assert!(!page.read && kept(&page).is_none(), "its values are not the display's");
    let read = AccessPage { read: true, ..page };
    assert!(kept(&read) == Some((Field::DisplayAccess1, 0)), "all off is the default");
    assert!(kept(&AccessPage { output: 4, ..read }).is_none(), "a fifth display");
}

#[test]
fn the_page_the_store_and_the_compositor_have_the_same_steps() {
    assert_eq!(MAG_STEPS, access_rule::MAG_STEPS);
    assert_eq!(MAG_STEPS, knobs::MAG_STEPS);
    assert_eq!([FILTERS, access_rule::FILTER_TRITAN + 1], [knobs::FILTERS; 2]);
    assert!(FIELDS[5..] == ACCESS_FIELDS, "first display first");
}
