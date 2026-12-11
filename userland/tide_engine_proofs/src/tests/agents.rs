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
//! The engine per-agent records as the service logs them: one for each
//! session beside the stats of each window, the session tokens and state as
//! the engine has them; and a window writes at most AGENTS_MAX of them, so
//! the feed stays bounded.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{Handle, Op};
use tide_engine::engine::agents::{Agent, State, AGENTS_MAX, AGENT_KIND};
use tide_engine::engine::stats::{KIND, SOURCE};
use tide_engine::service::Service;

#[test]
fn the_service_logs_each_window_s_agents() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let model = open_model(&mut svc, &mut h, kept[0].sha256);
    let (_, sess) = call(&mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
    let sess = get::<Handle>(&sess).id;
    call(&mut svc, &mut h, Op::Submit, &submit(sess, 3), &[&[1, 2, 3]]);
    while svc.busy() {
        svc.step(&mut h, 8).unwrap();
    }
    for _ in 0..2 {
        svc.step(&mut h, 8).unwrap();
    }
    let stats = h.events.iter().filter(|e| e.0 == KIND).count();
    let windows: Vec<Agent> = h
        .events
        .iter()
        .filter(|e| e.0 == AGENT_KIND)
        .map(|e| {
            assert_eq!(e.1, SOURCE);
            Agent::parse(&e.2).expect("one record")
        })
        .collect();
    assert_eq!(windows.len(), stats, "one agent beside each window's stats");
    let mut produced = 0;
    let mut made_ms = 0u64;
    for a in &windows {
        assert!(a.produced >= produced, "a request's tokens only grow");
        assert!(a.last_wave <= a.wave);
        produced = a.produced;
        made_ms += u64::from(a.tokens_per_s_milli) * 1200;
    }
    let last = windows.last().unwrap();
    assert_eq!(
        (last.produced, last.state, last.priority),
        (5, State::Idle, 1),
        "max_new made, waiting"
    );
    // Each rate is rounded down to a thousandth of a token a second.
    assert_eq!((made_ms + 500_000) / 1_000_000, 5, "the windows' rates add up to the tokens made");
}

#[test]
fn a_window_writes_at_most_agents_max() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let model = open_model(&mut svc, &mut h, kept[0].sha256);
    for _ in 0..AGENTS_MAX + 6 {
        call(&mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
    }
    for _ in 0..2 {
        svc.step(&mut h, 8).unwrap();
    }
    let window: Vec<Agent> = h
        .events
        .iter()
        .filter(|e| e.0 == AGENT_KIND)
        .map(|e| Agent::parse(&e.2).unwrap())
        .collect();
    assert_eq!(window.len(), AGENTS_MAX, "one window, bounded");
    assert!(
        window.windows(2).all(|w| w[0].session < w[1].session),
        "the lowest sessions, in order"
    );
    assert!(window.iter().all(|a| a.state == State::Idle && a.request == 0));
}
