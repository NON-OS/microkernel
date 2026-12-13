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
//! The crew when its workers wake late or never: a round ends once its
//! chunks are done, whoever ran them, and a worker that wakes after the
//! round has closed runs nothing from it.

use crate::crew_gate::{parked, Gate, Late};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;
use tide_engine::pool::{Crew, Pool};

/// A round of `len` values in chunks of 8 on its own thread, a chunk of a
/// worker taking `slow` and one of the poster a tenth of it; `None` if
/// the round did not end in 20 s.
fn round(c: &Arc<Crew<Late>>, len: usize, slow: Duration) -> Option<(Vec<f32>, bool)> {
    let (tx, rx) = mpsc::channel();
    let c = Arc::clone(c);
    std::thread::spawn(move || {
        let (poster, elsewhere) = (std::thread::current().id(), AtomicBool::new(false));
        let mut data = vec![0f32; len];
        c.chunks(&mut data, 8, &|i, chunk| {
            let mine = std::thread::current().id() == poster;
            elsewhere.fetch_or(!mine, Ordering::Relaxed);
            std::thread::sleep(if mine { slow / 10 } else { slow });
            chunk.iter_mut().for_each(|v| *v += i as f32 + 1.0);
        });
        tx.send((data, elsewhere.into_inner())).ok();
    });
    rx.recv_timeout(Duration::from_secs(20)).ok()
}

fn once(data: &[f32]) -> bool {
    data.chunks(8).enumerate().all(|(i, ch)| ch.iter().all(|v| *v == i as f32 + 1.0))
}

#[test]
fn a_round_ends_without_workers_that_have_not_woken() {
    let gate = Arc::new(Gate::default());
    let c = parked(&gate, 2);
    let (data, _) = round(&c, 64, Duration::ZERO).expect("the round waited for parked workers");
    assert!(once(&data));
    // The workers wake after the round has closed: they run nothing from
    // it, and the rounds after still run every chunk once.
    gate.release();
    for len in [17, 64, 333, 1000] {
        assert!(once(&round(&c, len, Duration::ZERO).expect("a later round ended").0));
    }
}

#[test]
fn a_round_waits_for_a_worker_inside_it() {
    let gate = Arc::new(Gate::default());
    gate.release();
    let c = parked(&gate, 1);
    // The worker is still in its slow chunk when the poster runs out of
    // chunks to take: the poster parks until the worker steps out.
    let mut ran = false;
    for _ in 0..3 {
        let (data, elsewhere) =
            round(&c, 40 * 8, Duration::from_millis(30)).expect("the worker never woke the poster");
        assert!(once(&data), "the round ended before the chunk of the worker was done");
        ran |= elsewhere;
    }
    assert!(ran, "the worker ran no chunk");
}
