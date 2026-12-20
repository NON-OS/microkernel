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

//! The switch probe of the Terminal bench, as shipped, on host threads: a
//! run makes its two notifications, plays every round with its partner,
//! stops it and frees both slots; a partner that never answers costs one
//! wait, not one per round, and is reported, not measured; and a slot that
//! cannot be made starts no thread.

#[cfg(test)]
#[path = "../../capsule_terminal/src/command/builtin/bench/switch.rs"]
mod switch;

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    use nonos_bench_core::Overhead;
    use nonos_libc::model;

    use super::switch::switch;

    /// The model is one table for the process: one test at a time.
    static ONE: Mutex<()> = Mutex::new(());

    fn fresh() -> std::sync::MutexGuard<'static, ()> {
        let g = ONE.lock().unwrap_or_else(|p| p.into_inner());
        model::fail_new(false);
        model::drop_signals(false);
        g
    }

    #[test]
    fn a_run_plays_every_round_and_leaves_no_slot() {
        let _g = fresh();
        let mut buf = [0u64; 2048];
        let s = switch(&mut buf, Overhead::measure(64)).expect("measured");
        assert_eq!(s.samples, 2048);
        assert!(s.p50 <= s.p95 && s.p95 <= s.p99 && s.p99 <= s.max);
        assert_eq!(model::live(), 0);
        let again = switch(&mut buf, Overhead::measure(64));
        assert!(again.is_ok(), "a second bench in the same Terminal runs too");
        assert_eq!(model::live(), 0);
    }

    #[test]
    fn a_partner_that_never_answers_is_reported_within_seconds() {
        let _g = fresh();
        model::drop_signals(true);
        let mut buf = [0u64; 2048];
        let at = Instant::now();
        let r = switch(&mut buf, Overhead::measure(64));
        model::drop_signals(false);
        assert_eq!(r.err(), Some("the partner stopped answering"));
        assert!(at.elapsed() < Duration::from_secs(10), "{:?}", at.elapsed());
        assert_eq!(model::live(), 0);
    }

    #[test]
    fn no_notification_starts_no_thread_and_keeps_no_slot() {
        let _g = fresh();
        model::fail_new(true);
        let mut buf = [0u64; 2048];
        let r = switch(&mut buf, Overhead::measure(64));
        model::fail_new(false);
        assert_eq!(r.err(), Some("no notification could be made"));
        assert_eq!(model::live(), 0);
    }
}
