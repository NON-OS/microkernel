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

//! Every interleaving loom's model allows of a process put to sleep on one
//! CPU, woken by an event or its deadline on another, and switched away from
//! in between, with a third CPU idle. Whatever the order, a Ready process is
//! on the run queue, a sleeping one has its deadline in the table, and a
//! Ready one that no CPU names any more has an idle CPU told of it, which
//! comes to the pick at once; its own timer tick, at most a period on,
//! would be the only other way. The slots are those of
//! `selection/on_cpu_slots.rs`; the steps around them keep the order of
//! `sleep_enter.rs`, `wake.rs`, `try_wake/retry.rs`, `hand_off.rs` and
//! `run_queue.rs`.

use crate::on_cpu_slots::{announce, enter, release, tell, Tell};
use crate::on_cpu_sync::{AtomicU32, Ordering};
use crate::sweep_step;
use loom::sync::{Arc, Mutex};
use loom::thread;

const CPUS: usize = 3;
/// The process that sleeps, and two others its CPU switches to.
const P: u32 = 7;
const Q: u32 = 8;
const R: u32 = 9;

const RUNNING: u32 = 0;
const READY: u32 = 1;
const SLEEPING: u32 = 2;

/// Every deadline of the model has passed by the time a sweep reads it.
const DEADLINE: u64 = 5;

struct Machine {
    owned: [AtomicU32; CPUS],
    leaving: [AtomicU32; CPUS],
    /// The pid whose kernel stack each CPU is on, which no other CPU may
    /// resume onto.
    stack: [AtomicU32; CPUS],
    /// The idle mark of each CPU, and the wakes sent to it.
    idle: [AtomicU32; CPUS],
    told: [AtomicU32; CPUS],
    queue: Mutex<Vec<u32>>,
    /// The state of P, under its state lock, and its deadline in the table.
    state: Mutex<u32>,
    table: Mutex<Option<u64>>,
    generation: AtomicU32,
}

impl Machine {
    fn new(state: u32, owned_by_first: u32, idle: [u32; CPUS]) -> Self {
        Machine {
            owned: [AtomicU32::new(owned_by_first), AtomicU32::new(0), AtomicU32::new(0)],
            leaving: [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)],
            stack: [AtomicU32::new(owned_by_first), AtomicU32::new(0), AtomicU32::new(0)],
            idle: idle.map(AtomicU32::new),
            told: [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)],
            queue: Mutex::new(Vec::new()),
            state: Mutex::new(state),
            table: Mutex::new((state == SLEEPING).then_some(DEADLINE)),
            generation: AtomicU32::new(0),
        }
    }

    fn queued(&self, pid: u32) -> bool {
        self.queue.lock().unwrap().contains(&pid)
    }

    /// `smp::wake_idle_cpu`: one CPU marked idle, its mark taken.
    fn wake_idle(&self, me: usize) {
        for cpu in (0..CPUS).filter(|&c| c != me) {
            if self.idle[cpu].swap(0, Ordering::AcqRel) == 1 {
                self.told[cpu].fetch_add(1, Ordering::AcqRel);
                return;
            }
        }
    }

    /// `on_cpu_wake::wake_for`.
    fn wake_for(&self, me: usize, pid: u32) {
        match tell(&self.owned, &self.leaving, me, pid) {
            Tell::Owner(cpu) => {
                self.told[cpu].fetch_add(1, Ordering::AcqRel);
            }
            Tell::Itself | Tell::Nobody => {}
            Tell::AnyIdle => self.wake_idle(me),
        }
    }

    /// `run_queue::add_to_run_queue`: a pid queued once, its CPU told.
    fn add_to_run_queue(&self, me: usize, pid: u32) {
        let inserted = {
            let mut q = self.queue.lock().unwrap();
            let fresh = !q.contains(&pid);
            if fresh {
                q.push(pid);
            }
            fresh
        };
        if inserted {
            self.wake_for(me, pid);
        }
    }

    /// `on_cpu_switch::enter`, and the switch made: this CPU is on the stack
    /// of `next` from then on.
    fn switch(&self, me: usize, next: u32) {
        let e = enter(&self.owned[me], &self.leaving[me], next);
        if e.freed != 0 {
            announce(e.freed, |p| self.queued(p), || self.wake_idle(me));
        }
        self.stack[me].store(next, Ordering::SeqCst);
    }

    /// `on_cpu_settle::release_leaving`: back in a restored context, or a tick.
    fn settle(&self, me: usize) {
        let left = release(&self.leaving[me]);
        if left != 0 {
            announce(left, |p| self.queued(p), || self.wake_idle(me));
        }
    }

    /// `sleep_enter::enter_sleep` with a token.
    fn enter_sleep(&self, token: u32) {
        let mut state = self.state.lock().unwrap();
        if self.generation.load(Ordering::Acquire) != token {
            return;
        }
        self.queue.lock().unwrap().retain(|&p| p != P);
        *state = SLEEPING;
        *self.table.lock().unwrap() = Some(DEADLINE);
    }

    /// `hand_off::requeue`, from the yield that follows the sleep.
    fn requeue(&self, me: usize) {
        let ready = {
            let mut state = self.state.lock().unwrap();
            if *state == RUNNING {
                *state = READY;
            }
            *state == READY
        };
        if ready {
            self.add_to_run_queue(me, P);
        }
    }

    /// The transition every wake makes under the state lock.
    fn ready(&self, state: &mut u32) -> bool {
        let sleeping = *state == SLEEPING;
        if sleeping {
            *state = READY;
            *self.table.lock().unwrap() = None;
        }
        sleeping
    }

    /// `wake::wake_process`, an event for P.
    fn wake_process(&self, me: usize) {
        self.generation.fetch_add(1, Ordering::AcqRel);
        let woke = self.ready(&mut self.state.lock().unwrap());
        if woke {
            self.add_to_run_queue(me, P);
        }
    }

    /// `try_wake::try_wake_due`: false while the state lock is held elsewhere.
    fn try_wake_due(&self, me: usize) -> bool {
        self.generation.fetch_add(1, Ordering::AcqRel);
        let woke = match self.state.try_lock() {
            Ok(mut state) => self.ready(&mut state),
            Err(_) => return false,
        };
        if woke {
            self.add_to_run_queue(me, P);
        }
        true
    }

    /// `sweep::check_sleeping_processes` for P, its deadline past.
    fn sweep(&self, me: usize) {
        let Some(at) = *self.table.lock().unwrap() else { return };
        let take = |_| *self.table.lock().unwrap() = None;
        let keep = |_, at| {
            self.table.lock().unwrap().get_or_insert(at);
        };
        sweep_step::due((P, at), take, |_| self.try_wake_due(me), keep);
    }

    /// `claim::claim` of P by CPU `me`, at its next look: Ready, and named by
    /// no other CPU.
    fn claim(&self, me: usize) -> bool {
        let mut state = self.state.lock().unwrap();
        let held = (0..CPUS).filter(|&c| c != me).any(|c| {
            self.owned[c].load(Ordering::SeqCst) == P || self.leaving[c].load(Ordering::SeqCst) == P
        });
        let take = *state == READY && !held;
        if take {
            let on =
                (0..CPUS).filter(|&c| c != me).any(|c| self.stack[c].load(Ordering::SeqCst) == P);
            assert!(!on, "P was claimed while another CPU is on its stack");
            *state = RUNNING;
            self.owned[me].store(P, Ordering::SeqCst);
        }
        take
    }

    fn named(&self, pid: u32) -> bool {
        (0..CPUS).any(|c| {
            self.owned[c].load(Ordering::SeqCst) == pid
                || self.leaving[c].load(Ordering::SeqCst) == pid
        })
    }

    /// What holds once every CPU has stopped: no wake lost, no process
    /// stranded.
    fn settled(&self) {
        let state = *self.state.lock().unwrap();
        let queued = self.queued(P);
        if state == READY {
            assert!(queued, "P is Ready and on no run queue");
        }
        if state == SLEEPING {
            assert!(self.table.lock().unwrap().is_some(), "P sleeps with no deadline");
        }
        if state == READY && !self.named(P) {
            assert!(
                self.told[2].load(Ordering::Acquire) > 0,
                "P is claimable and no idle CPU was told"
            );
        }
    }
}

/// The CPU of a sleeping P switches to Q, which starts from user mode and
/// settles nothing, and then from Q to R, while another CPU wakes P: the
/// second switch puts P out of the slot that named it as left, and an idle
/// CPU is told, whether the wake came before or after.
#[test]
fn a_pid_put_out_of_the_left_slot_is_said_claimable() {
    loom::model(|| {
        let m = Arc::new(Machine::new(SLEEPING, P, [0, 0, 1]));
        let waker = {
            let m = m.clone();
            thread::spawn(move || m.wake_process(1))
        };
        m.switch(0, Q);
        m.switch(0, R);
        waker.join().unwrap();
        assert!(!m.named(P));
        m.settled();
        assert_eq!(*m.state.lock().unwrap(), READY);
    });
}

/// A switch put P out of the left slot and was then refused: the slots put
/// back name P no more, as this CPU is off its stack.
#[test]
fn a_refused_switch_names_no_pid_it_had_put_out() {
    loom::model(|| {
        let m = Machine::new(SLEEPING, Q, [0, 0, 1]);
        m.leaving[0].store(P, Ordering::SeqCst);
        let e = enter(&m.owned[0], &m.leaving[0], R);
        assert_eq!(e.freed, P);
        m.owned[0].store(e.owned, Ordering::SeqCst);
        m.leaving[0].store(e.leaving, Ordering::SeqCst);
        assert!(!m.named(P), "the undo named P again");
    });
}

/// P goes to sleep on CPU 0, which yields and switches to Q, restored there;
/// CPU 1 sends P an event meanwhile, before, between or after any step.
#[test]
fn a_sleeper_woken_across_a_switch_is_queued_and_told() {
    loom::model(|| {
        let m = Arc::new(Machine::new(RUNNING, P, [0, 0, 1]));
        let waker = {
            let m = m.clone();
            thread::spawn(move || m.wake_process(1))
        };
        let token = m.generation.load(Ordering::Acquire);
        m.enter_sleep(token);
        m.requeue(0);
        m.switch(0, Q);
        m.settle(0);
        waker.join().unwrap();
        assert!(!m.named(P), "CPU 0 still names P after settling");
        m.settled();
    });
}

/// The same with the deadline of P instead of an event: a tick of CPU 1
/// sweeps meanwhile, and the next tick sweeps again. P sleeps past neither.
#[test]
fn a_deadline_swept_across_a_switch_ends_the_sleep() {
    loom::model(|| {
        let m = Arc::new(Machine::new(RUNNING, P, [0, 0, 1]));
        let ticker = {
            let m = m.clone();
            thread::spawn(move || m.sweep(1))
        };
        let token = m.generation.load(Ordering::Acquire);
        m.enter_sleep(token);
        m.requeue(0);
        m.switch(0, Q);
        m.settle(0);
        ticker.join().unwrap();
        m.sweep(1);
        m.settled();
        assert_ne!(*m.state.lock().unwrap(), SLEEPING, "P slept past its deadline");
    });
}

/// CPU 0 halts on the stack of a sleeping P, marked idle, as a yield parks
/// it; CPU 1 wakes P. Only CPU 0 may claim P, and CPU 0 is the one told.
#[test]
fn the_cpu_parked_on_a_sleeper_is_told_of_its_wake() {
    loom::model(|| {
        let m = Arc::new(Machine::new(SLEEPING, P, [1, 0, 1]));
        let waker = {
            let m = m.clone();
            thread::spawn(move || m.wake_process(1))
        };
        waker.join().unwrap();
        assert!(m.queued(P));
        assert_eq!(m.told[0].load(Ordering::Acquire), 1, "the owner of P was not told");
    });
}

/// Three CPUs at once: CPU 0 switches from a sleeping P to Q and on to R,
/// CPU 1 wakes P, and CPU 2, idle, looks once, at its tick, whenever that
/// falls. P is claimed by CPU 2 off no stack in use, or CPU 2 has been told
/// of it and has yet to look again.
#[test]
fn an_idle_cpu_told_of_a_claimable_pid_takes_it() {
    loom::model(|| {
        let m = Arc::new(Machine::new(SLEEPING, P, [0, 0, 1]));
        let waker = {
            let m = m.clone();
            thread::spawn(move || m.wake_process(1))
        };
        let idle = {
            let m = m.clone();
            thread::spawn(move || m.claim(2))
        };
        m.switch(0, Q);
        m.switch(0, R);
        waker.join().unwrap();
        let took = idle.join().unwrap();
        let state = *m.state.lock().unwrap();
        assert!(took || state == READY);
        assert!(took || m.told[2].load(Ordering::Acquire) > 0, "P waits for a tick");
    });
}
