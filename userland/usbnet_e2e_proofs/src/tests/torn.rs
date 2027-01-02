// NONOS Operating System (AGPL-3.0-or-later)
//! The adapter torn out while frames come in through it, and at every step
//! of the bind.

use nonos_usbnet::run::LOST_AFTER;

use super::each_adapter;
use crate::device::link_up;
use crate::world::World;

each_adapter!(
    torn_out_while_receiving_it_is_given_back_and_found_again,
    torn_out_at_any_step_of_its_bind_it_is_found_again,
);

fn leases_again(w: &mut World) {
    w.cable.plug();
    w.bind();
    assert!(w.within(10_000, |w| w.leased().is_some()), "no lease after it was put back");
}

fn torn_out_while_receiving_it_is_given_back_and_found_again(name: &str) {
    let mut w = World::up(name);
    assert!(w.within(5_000, |w| w.leased().is_some()), "no lease");
    let s = w.socket(4000);
    w.cable.look().torn_in = Some(3);
    let mut came = 0;
    for fill in 0..20 {
        w.send(s, fill);
        w.within(10, |_| true);
        while let Some(back) = w.came(s) {
            assert!(back.iter().all(|&b| b == back[0]), "a frame made of two");
            came += 1;
        }
    }
    assert!(!w.cable.look().plugged, "nothing came in");
    assert!(came < 3, "{came} datagrams, the third frame in was cut");
    assert!(w.within(5_000, |w| !w.cable.look().seen.disabled.is_empty()), "never given back");
    assert!(w.within(2_000, |w| w.leased().is_none()), "a lease with no adapter");
    {
        let seen = &w.cable.look().seen;
        assert_eq!(seen.disabled, seen.enabled, "its one slot, once");
        assert!(seen.on_gone <= 4 * LOST_AFTER, "{} transfers to a gone adapter", seen.on_gone);
    }
    leases_again(&mut w);
}

/// Torn out at request `step` of the bind; whether the bind got that far.
fn torn_at_step(name: &str, step: u32) -> bool {
    let mut w = World::new(name);
    w.cable.carrier(true);
    w.cable.plug();
    w.cable.look().torn_on = Some(step);
    if w.within(20_000, |w| link_up(w.port) == Some(true)) && w.cable.look().plugged {
        return false;
    }
    let given_back = |w: &World| {
        link_up(w.port);
        let s = w.cable.look();
        !s.plugged && s.seen.disabled == s.seen.enabled
    };
    assert!(w.within(20_000, given_back), "step {step}: its slot was kept");
    leases_again(&mut w);
    true
}

fn torn_out_at_any_step_of_its_bind_it_is_found_again(name: &str) {
    let steps = (1..).take_while(|&step| torn_at_step(name, step)).count();
    assert!(steps >= 5, "{steps} requests are no bind");
}
