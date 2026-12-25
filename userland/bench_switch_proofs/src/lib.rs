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
//! cannot be made starts no thread. A make, signal or wait the kernel
//! refuses (a handle that holds nothing, an object of the wrong kind, a
//! right missing, a slot taken) is shown on the Terminal line in the words
//! of nonos_libc for that call, each case on its own.

extern crate alloc;

#[cfg(test)]
#[path = "../../capsule_terminal/src/command/builtin/bench/switch.rs"]
mod switch;

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    use nonos_bench_core::Overhead;
    use nonos_libc::model;

    use super::switch::{switch, Unmeasured};

    /// The model is one table for the process: one test at a time.
    static ONE: Mutex<()> = Mutex::new(());

    const ENOENT: i64 = -2;
    const EPERM: i64 = -1;
    const EAGAIN: i64 = -11;
    const EBUSY: i64 = -16;
    const EINVAL: i64 = -22;
    const EBADF: i64 = -9;

    fn fresh() -> std::sync::MutexGuard<'static, ()> {
        let g = ONE.lock().unwrap_or_else(|p| p.into_inner());
        calm();
        g
    }

    fn calm() {
        model::refuse_new(0);
        model::refuse_signal(0);
        model::refuse_wait(0);
        model::drop_signals(false);
    }

    fn run() -> Result<nonos_bench_core::Summary, Unmeasured> {
        let mut buf = [0u64; 2048];
        let r = switch(&mut buf, Overhead::measure(64));
        calm();
        r
    }

    /// The run measured nothing, for `what`, with `words` from the kernel's
    /// refusal; the Terminal line says both, and no slot is left.
    fn shows(r: Result<nonos_bench_core::Summary, Unmeasured>, what: &str, words: &str) {
        let Err(why) = r else { panic!("measured, with a refusal") };
        assert_eq!((why.what, why.refused), (what, Some(words)));
        assert_ne!(words, "the call was refused", "{what}: no plain words");
        let line = format!("switch     {what}: {words}, nothing measured");
        assert_eq!(String::from_utf8(why.line()).unwrap(), line);
        assert_eq!(model::live(), 0, "{what}: a slot was left");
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
        let at = Instant::now();
        let r = run();
        let Err(why) = r else { panic!("measured, with a refusal") };
        assert_eq!(why, Unmeasured { what: "the partner stopped answering", refused: None });
        assert_eq!(
            String::from_utf8(why.line()).unwrap(),
            "switch     the partner stopped answering, nothing measured"
        );
        assert!(at.elapsed() < Duration::from_secs(10), "{:?}", at.elapsed());
        assert_eq!(model::live(), 0);
    }

    #[test]
    fn no_notification_starts_no_thread_and_keeps_no_slot() {
        let _g = fresh();
        model::refuse_new(EAGAIN);
        let r = run();
        let words = "this program already holds as many objects as it may";
        shows(r, "no notification could be made", words);
    }

    /// A bad handle: the slot holds nothing.
    #[test]
    fn a_handle_that_holds_nothing_is_said_plainly() {
        let _g = fresh();
        model::refuse_signal(ENOENT);
        shows(run(), "a signal was refused", "nothing is held at that handle");
        model::refuse_wait(ENOENT);
        shows(run(), "a wait was refused", "nothing is held at that handle");
    }

    /// A handle past the table: named not valid, not the wrong kind.
    #[test]
    fn a_handle_that_is_not_valid_is_named_so() {
        let _g = fresh();
        model::refuse_signal(EBADF);
        shows(run(), "a signal was refused", "that handle is not valid");
        model::refuse_wait(EBADF);
        shows(run(), "a wait was refused", "that handle is not valid");
        model::refuse_new(EBADF);
        shows(run(), "no notification could be made", "that handle is not valid");
    }

    /// The wrong type: the handle names an object of another kind.
    #[test]
    fn an_object_of_the_wrong_kind_is_said_plainly() {
        let _g = fresh();
        model::refuse_signal(EINVAL);
        shows(run(), "a signal was refused", "that is not a notification");
        model::refuse_wait(EINVAL);
        shows(run(), "a wait was refused", "that is not a notification");
        model::refuse_new(EINVAL);
        shows(
            run(),
            "no notification could be made",
            "that is not a kind of object that can be made",
        );
    }

    /// A right missing: the handle is held without the right the call needs.
    #[test]
    fn a_right_missing_is_said_plainly() {
        let _g = fresh();
        let no_powers = "; or this program has no powers left to make the call";
        model::refuse_signal(EPERM);
        let words = format!("the notification is not held with the right to signal{no_powers}");
        shows(run(), "a signal was refused", &words);
        model::refuse_wait(EPERM);
        let words = format!("the notification is not held with the right to wait{no_powers}");
        shows(run(), "a wait was refused", &words);
        model::refuse_new(EPERM);
        let words = format!("this program may not make objects{no_powers}");
        shows(run(), "no notification could be made", &words);
    }

    /// A slot already taken: the Terminal holds something where the probe
    /// makes its notification, and the kernel answers EBUSY.
    #[test]
    fn a_slot_already_taken_is_said_plainly_and_kept() {
        let _g = fresh();
        assert_eq!(nonos_libc::object_new(nonos_libc::KIND_NOTIFICATION, 1), 0);
        let r = run();
        let Err(why) = r else { panic!("measured, with a refusal") };
        assert_eq!(why.refused, Some("the slot to put it in is already taken"));
        assert_eq!(
            String::from_utf8(why.line()).unwrap(),
            "switch     no notification could be made: the slot to put it in is already taken, \
             nothing measured"
        );
        assert_eq!(nonos_libc::cap_delete(1), 0);
        assert_eq!(model::live(), 0);
        assert_eq!(
            nonos_libc::call_refusal(nonos_libc::ObjectCall::New, EBUSY),
            why.refused.unwrap()
        );
        // The second slot taken: the first, made here, is deleted again.
        assert_eq!(nonos_libc::object_new(nonos_libc::KIND_NOTIFICATION, 2), 0);
        let Err(why) = run() else { panic!("measured, with slot 2 taken") };
        assert_eq!(why.refused, Some("the slot to put it in is already taken"));
        assert_eq!(model::live(), 1, "slot 1 made here is deleted, slot 2 kept");
        assert_eq!(nonos_libc::cap_delete(2), 0);
        assert_eq!(model::live(), 0);
    }
}
