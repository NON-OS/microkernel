// NONOS Operating System (AGPL-3.0-or-later)
//! An adapter net.core is not bound to, as while it uses another network:
//! all it is asked is its link, once a second.

use super::each_adapter;
use crate::device::link_up;
use crate::world::World;

each_adapter!(@ rtl8153
    its_link_follows_the_cable
    torn_out_it_is_given_back_and_found_again
    one_that_cannot_say_its_link_is_kept
    one_that_misses_a_request_now_and_then_is_kept
);
each_adapter!(@ ax88179
    its_link_follows_the_cable
    torn_out_it_is_given_back_and_found_again
    one_that_cannot_say_its_link_is_kept
    one_that_misses_a_request_now_and_then_is_kept
);
each_adapter!(@ ncm
    its_link_follows_the_cable
    torn_out_it_is_given_back_and_found_again
    one_that_cannot_say_its_link_is_kept
    one_that_misses_a_request_now_and_then_is_kept
);
each_adapter!(@ ecm
    its_link_follows_the_cable
    torn_out_it_is_given_back_and_found_again
    one_that_cannot_say_its_link_is_kept
    one_that_misses_a_request_now_and_then_is_kept
);

/// Ask for the link once a second until it reads `up`.
fn reads(w: &World, up: bool) -> bool {
    (0..30).any(|_| {
        nonos_libc::advance(1_000);
        link_up(w.port) == Some(up)
    })
}

fn its_link_follows_the_cable(name: &str) {
    let w = World::new(name);
    w.cable.plug();
    for up in [false, true, false, true] {
        w.cable.carrier(up);
        assert!(reads(&w, up), "the link does not read {up}");
    }
    assert_eq!(w.cable.look().seen.addressed, 1, "the adapter was kept");
}

fn torn_out_it_is_given_back_and_found_again(name: &str) {
    let mut w = World::new(name);
    w.cable.plug();
    w.cable.carrier(true);
    assert!(reads(&w, true), "never bound");
    w.cable.carrier(false);
    assert!(reads(&w, false));
    w.cable.unplug();
    for _ in 0..180 {
        nonos_libc::advance(1_000);
        assert_eq!(link_up(w.port), Some(false), "a link with no adapter");
    }
    assert_eq!(w.cable.look().seen.disabled.len(), 1, "never given back");
    w.cable.carrier(true);
    w.cable.plug();
    w.bind();
    assert!(w.within(5_000, |w| w.leased().is_some()), "no lease");
}

fn one_that_cannot_say_its_link_is_kept(name: &str) {
    let w = World::new(name);
    w.cable.carrier(true);
    w.cable.plug();
    assert!(reads(&w, true), "never bound");
    w.cable.look().dumb = true;
    for _ in 0..300 {
        nonos_libc::advance(1_000);
        link_up(w.port);
    }
    assert!(w.cable.look().seen.disabled.is_empty(), "given back while in its port");
}

/// Ten looks go unanswered, half a minute and more apart.
fn one_that_misses_a_request_now_and_then_is_kept(name: &str) {
    let w = World::new(name);
    w.cable.carrier(true);
    w.cable.plug();
    assert!(reads(&w, true), "never bound");
    w.cable.carrier(false);
    assert!(reads(&w, false));
    for _ in 0..10 {
        (w.cable.look().dumb, w.cable.look().deaf) = (true, 1);
        let missed = (0..30).any(|_| {
            nonos_libc::advance(1_000);
            link_up(w.port);
            w.cable.look().deaf == 0
        });
        assert!(missed, "the adapter was never asked");
        w.cable.look().dumb = false;
        for _ in 0..30 {
            nonos_libc::advance(1_000);
            link_up(w.port);
        }
    }
    assert!(w.cable.look().seen.disabled.is_empty(), "given back while in its port");
}
