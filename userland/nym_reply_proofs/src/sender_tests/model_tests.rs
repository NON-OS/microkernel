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

//! Departures against the Loopix model at each profile, and a clock that
//! falls far behind.

use super::run::{departures, per_second, poisson, run};
use super::*;

#[test]
fn the_sender_leaves_as_the_model_says() {
    let real = run(LOW_RATE, HOUR, &[], 1, None, false);
    let mut m = SplitMix(2);
    let mut draw = || m.next();
    let rates = Rates { send_mean_ns: LOW_RATE.send_mean_ns, loop_mean_ns: LOW_RATE.loop_mean_ns };
    let (model, _) = loopix(&[], HOUR, rates, &mut draw);
    let (d, p) = ks_two_sample(&gaps(&departures(&real)), &gaps(&model));
    println!(
        "sender vs model, low rate, gaps: n={} vs {} D={d:.4} p={p:.3}",
        real.gateway.left.len(),
        model.len()
    );
    assert!(p > 0.01, "D={d} p={p}");
    let rate = real.gateway.left.len() as f64 / 3600.0;
    assert!((5.0..6.0).contains(&rate), "{rate} packets a second");
}

#[test]
fn idle_and_active_are_one_distribution_at_each_profile() {
    for (name, profile, mean) in [("low", LOW_RATE, SECOND), ("nym", NYM_RATE, SECOND / 10)] {
        let idle = run(profile, HOUR, &[], 10, None, false);
        let mut a = SplitMix(11);
        let arrivals = poisson(&mut a, mean, HOUR, 1);
        let active = run(profile, HOUR, &arrivals, 12, None, false);
        let (dg, pg) = ks_two_sample(&gaps(&departures(&idle)), &gaps(&departures(&active)));
        let (dc, pc) = ks_two_sample(&per_second(&idle, HOUR), &per_second(&active, HOUR));
        let mut waits: Vec<u64> =
            active.done.iter().map(|&(id, at)| at - active.arrived[id as usize]).collect();
        waits.sort_unstable();
        let mean_ms = waits.iter().sum::<u64>() as f64 / waits.len() as f64 / 1e6;
        let p50 = waits[waits.len() / 2] as f64 / 1e6;
        let p99 = waits[waits.len() * 99 / 100] as f64 / 1e6;
        println!(
            "{name}: gaps D={dg:.4} p={pg:.3}; per-second D={dc:.4} p={pc:.3}; {} messages, wait mean {mean_ms:.0} ms p50 {p50:.0} ms p99 {p99:.0} ms",
            waits.len()
        );
        assert!(pg > 0.05 && pc > 0.05, "{name}: {pg} {pc}");
        assert_eq!(waits.len(), arrivals.len(), "every message left within the hour");
    }
}

#[test]
fn a_clock_far_behind_starts_again_rather_than_bursting() {
    let mut rng = SplitMix(61);
    let mut c = Clocks::start(0, NYM_RATE, rng.next(), rng.next());
    let late = 30 * SECOND;
    let mut fired = 0;
    while c.take(late, NYM_RATE, rng.next()).is_some() {
        fired += 1;
    }
    // Each clock fires once and starts again from now.
    assert_eq!(fired, 2);
    assert!(c.next_ns() > late && late + RESYNC_NS > late);
}

#[test]
fn what_each_profile_lets_a_client_send_and_receive() {
    // From the capsule's own packet constants. Outbound: one message packet
    // a sending tick. Inbound: each reply packet spends one reply block, and
    // blocks go out in top up packets on the same clock, so a tick of top up
    // buys as many replies as blocks fit in a packet. An upper bound: it
    // leaves out acknowledgements and the blocks a request carries itself.
    use crate::sphinx::constants::{
        ACK_PAYLOAD_SIZE, HEADER_SIZE, PAYLOAD_KEY_SEED_SIZE, REGULAR_PACKET_PLAINTEXT,
    };
    let per_packet = REGULAR_PACKET_PLAINTEXT - (19 + HEADER_SIZE + ACK_PAYLOAD_SIZE) - 32 - 7;
    let hops = 4;
    let block = 16 + HEADER_SIZE + 32 + hops * PAYLOAD_KEY_SEED_SIZE;
    let blocks_per_packet = per_packet / block;
    for (name, profile) in [("low", LOW_RATE), ("nym", NYM_RATE)] {
        let ticks = SECOND as f64 / profile.send_mean_ns as f64;
        let up = ticks * per_packet as f64 / 1024.0;
        let down = ticks * blocks_per_packet as f64 * per_packet as f64 / 1024.0;
        println!(
            "{name}: {ticks:.0} sending ticks/s, {per_packet} B a packet, {blocks_per_packet} blocks a top up: \
             up to {up:.1} KiB/s out, {down:.1} KiB/s in"
        );
        assert!(up > 0.0 && down > up);
        // The status op reports the same, in whole KiB a second.
        let (out, inbound) =
            crate::mixnet::ceiling::ceilings(profile, per_packet as u64, blocks_per_packet as u64);
        assert_eq!((u64::from(out), u64::from(inbound)), (up as u64, down as u64));
    }
    assert_eq!(
        crate::mixnet::ceiling::ceilings(LOW_RATE, per_packet as u64, blocks_per_packet as u64),
        (7, 23)
    );
    assert_eq!(
        crate::mixnet::ceiling::ceilings(NYM_RATE, per_packet as u64, blocks_per_packet as u64),
        (78, 234)
    );
}
