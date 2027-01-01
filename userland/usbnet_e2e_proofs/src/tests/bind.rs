// NONOS Operating System (AGPL-3.0-or-later)
//! A bind that fails partway, and an adapter put in late.

use super::each_adapter;
use crate::device::link_up;
use crate::world::World;

each_adapter!(a_bind_that_fails_is_tried_again, an_adapter_put_in_late_is_found);

fn a_bind_that_fails_is_tried_again(name: &str) {
    let mut w = World::new(name);
    w.cable.look().deaf = 1;
    w.cable.carrier(true);
    w.cable.plug();
    w.bind();
    assert!(w.within(5_000, |w| w.leased().is_some()), "no lease");
    let s = w.cable.look();
    assert_eq!((s.seen.enabled.len(), s.seen.disabled.len()), (2, 1), "the first slot is back");
}

fn an_adapter_put_in_late_is_found(name: &str) {
    let mut w = World::new(name);
    w.cable.carrier(true);
    assert!(!w.within(120_000, |w| link_up(w.port) != Some(false)), "a link with no adapter");
    assert!(w.cable.look().seen.enabled.is_empty(), "a slot for an empty port");
    w.cable.plug();
    w.bind();
    assert!(w.within(5_000, |w| w.leased().is_some()), "no lease");
}
