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

//! No receiver sleeps on a message that is already in its inbox.
//!
//! `recv_from_inbox` reads the wake token, looks at the inbox, and sleeps
//! only through `sleep_until_unless_woken`, which refuses under the state
//! lock when the token moved. `MkIpcSendToPid` enqueues and then calls
//! `wake_process`, which bumps the token and, under the same state lock,
//! makes a Sleeping receiver Ready. The receive is a loop of those steps and
//! senders run on other CPUs, so the property is about every interleaving,
//! not any one function. This module is that protocol written out step for
//! step, with the source line each step stands for, and an exhaustive search
//! over every interleaving of one receiver against one or two senders.
//!
//! What it proves: with the token, no interleaving ends with every sender
//! done, the receiver Sleeping, and a message still queued. What it does not:
//! that the kernel source is this model. The correspondence is by reading,
//! one step to one line, and each mutant below is a real past or plausible
//! edit to those lines that the search must catch, so a model too weak to
//! see the race fails its own tests. This is tested evidence for
//! `recv_from_inbox`, not a proof of it.
//!
//! Assumptions, each stated where it holds:
//! - One receiver per inbox. A thread receives only from its own
//!   `proc.<tid>` inbox or an endpoint it owns: `resolve_for_recv`
//!   (`ipc/inbox_name.rs`) maps endpoint 0 to the caller's own inbox and
//!   refuses a named endpoint whose owner pid is not the caller's. So no two
//!   threads ever block on one inbox, and the model has one receiver.
//! - No deadline. The model has no timeout path: a timeout can only wake the
//!   receiver earlier, which can never strand a message, so the property is
//!   unaffected. The model says nothing about MIRC's timeout semantics.
//! - The pass bound is slack, not assumed. Every refused sleep and every
//!   empty recheck is caused by a sender's bump or enqueue, so with at most
//!   two senders the receiver makes at most two extra passes. Both the search
//!   and the Kani harness assert that no explored state reaches
//!   `MAX_PASSES`, so the bound never cuts a schedule short.

/// The receiver's process state, as `ProcessState` has it for this purpose.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Proc {
    Running,
    Sleeping,
    Ready,
}

/// Which version of the receive to run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variant {
    /// The kernel as it is: token read before the inbox check, and the sleep
    /// refused under the state lock when the token moved.
    Kernel,
    /// The sleep ignores the token (`sleep_until` in place of
    /// `sleep_until_unless_woken`).
    NoTokenCheck,
    /// The token is read after the inbox check instead of before it.
    TokenAfterCheck,
}

/// What a sender does once its message is in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Sender {
    /// `try_enqueue_strict`, which wakes the owner after the enqueue
    /// (nonos_inbox/enqueue.rs), as every send path now does.
    Wakes,
    /// An enqueue and nothing after: what init did with the focus frame of a
    /// new window instance (instance_spawn/boot_frame.rs) before the enqueue
    /// woke the owner itself.
    EnqueuesOnly,
}

/// Where the receiver is in one pass of the `recv_from_inbox` loop.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Pc {
    /// `let token = crate::sched::wake_token(pid);`
    ReadToken,
    /// `if let Some(msg) = try_dequeue_existing(..) { return taken(..) }`
    CheckInbox,
    /// TokenAfterCheck only: the token read moved after the inbox check.
    ReadTokenLate,
    /// `sleep_until_unless_woken(pid, deadline, token)` = `enter_sleep`.
    EnterSleep,
    /// Blocked until a wake makes the process Ready.
    Asleep,
    /// After the sleep: `try_dequeue_existing` once more, else loop.
    RecheckInbox,
    /// Returned with a message.
    Done,
}

/// Where one sender is in `sys_ipc_send_to_pid` followed by `wake_process`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Sp {
    /// `try_enqueue_strict(&dest, msg)`
    Enqueue,
    /// `wake_slot(pid).fetch_add(1, AcqRel)`
    Bump,
    /// Under `pcb.state.lock()`: Sleeping becomes Ready.
    Transition,
    Finished,
}

#[derive(Clone, PartialEq, Eq, Debug, Hash)]
struct World {
    generation: u64,
    token: u64,
    queued: u32,
    proc_state: Proc,
    pc: Pc,
    passes: u8,
    senders: [Sp; 2],
    kinds: [Sender; 2],
}

/// The most loop passes the search lets the receiver make. Each refused
/// sleep is one pass, and each sender can cause at most one refusal, so two
/// senders need at most three passes; four leaves margin, and every explored
/// state is asserted to stay below it (`slack`).
const MAX_PASSES: u8 = 4;

impl World {
    fn new(senders: usize) -> Self {
        Self::with(&[Sender::Wakes; 2][..senders.min(2)])
    }

    fn with(kinds: &[Sender]) -> Self {
        let mut s = [Sp::Finished; 2];
        let mut k = [Sender::Wakes; 2];
        for (i, &kind) in kinds.iter().take(2).enumerate() {
            (s[i], k[i]) = (Sp::Enqueue, kind);
        }
        World {
            generation: 0,
            token: 0,
            queued: 0,
            proc_state: Proc::Running,
            pc: Pc::ReadToken,
            passes: 0,
            senders: s,
            kinds: k,
        }
    }

    fn receiver_can_step(&self) -> bool {
        match self.pc {
            Pc::Done => false,
            Pc::Asleep => self.proc_state == Proc::Ready,
            _ => self.passes < MAX_PASSES,
        }
    }

    fn step_receiver(&mut self, v: Variant) {
        match self.pc {
            Pc::ReadToken => {
                if v != Variant::TokenAfterCheck {
                    self.token = self.generation;
                }
                self.pc = Pc::CheckInbox;
            }
            Pc::CheckInbox => {
                if self.queued > 0 {
                    self.queued -= 1;
                    self.pc = Pc::Done;
                } else if v == Variant::TokenAfterCheck {
                    self.pc = Pc::ReadTokenLate;
                } else {
                    self.pc = Pc::EnterSleep;
                }
            }
            Pc::ReadTokenLate => {
                self.token = self.generation;
                self.pc = Pc::EnterSleep;
            }
            Pc::EnterSleep => {
                // enter_sleep, all under the state lock: a moved token
                // returns without sleeping, which sends the loop round.
                let refused = v != Variant::NoTokenCheck && self.generation != self.token;
                if refused {
                    self.passes += 1;
                    self.pc = Pc::ReadToken;
                } else {
                    self.proc_state = Proc::Sleeping;
                    self.pc = Pc::Asleep;
                }
            }
            Pc::Asleep => {
                // Woken: the scheduler runs it again.
                self.proc_state = Proc::Running;
                self.pc = Pc::RecheckInbox;
            }
            Pc::RecheckInbox => {
                if self.queued > 0 {
                    self.queued -= 1;
                    self.pc = Pc::Done;
                } else {
                    self.passes += 1;
                    self.pc = Pc::ReadToken;
                }
            }
            Pc::Done => {}
        }
    }

    fn step_sender(&mut self, i: usize) {
        self.senders[i] = match self.senders[i] {
            Sp::Enqueue => {
                self.queued += 1;
                match self.kinds[i] {
                    Sender::Wakes => Sp::Bump,
                    Sender::EnqueuesOnly => Sp::Finished,
                }
            }
            Sp::Bump => {
                self.generation += 1;
                Sp::Transition
            }
            Sp::Transition => {
                if self.proc_state == Proc::Sleeping {
                    self.proc_state = Proc::Ready;
                }
                Sp::Finished
            }
            Sp::Finished => Sp::Finished,
        };
    }

    fn senders_done(&self) -> bool {
        self.senders.iter().all(|s| *s == Sp::Finished)
    }

    /// The pass bound was never what stopped the receiver.
    fn slack(&self) -> bool {
        self.passes < MAX_PASSES
    }

    /// The bad end: nobody left to wake it, asleep, with mail waiting.
    fn stranded(&self) -> bool {
        self.senders_done() && self.proc_state == Proc::Sleeping && self.queued > 0
    }
}

/// Every interleaving of one receiver and `senders` senders, depth first.
/// Returns the first stranded schedule found, as the actor taken at each
/// step (0 = receiver, 1.. = sender), or None when there is none.
pub fn find_stranding(v: Variant, senders: usize) -> Option<Vec<u8>> {
    let mut trace = Vec::new();
    search(&World::new(senders), v, &mut trace)
}

/// `find_stranding` with senders of these kinds, two at most.
pub fn find_stranding_by(v: Variant, kinds: &[Sender]) -> Option<Vec<u8>> {
    let mut trace = Vec::new();
    search(&World::with(kinds), v, &mut trace)
}

fn search(w: &World, v: Variant, trace: &mut Vec<u8>) -> Option<Vec<u8>> {
    assert!(w.slack(), "the pass bound was reached: {trace:?}");
    if w.stranded() {
        return Some(trace.clone());
    }
    if w.receiver_can_step() {
        let mut next = w.clone();
        next.step_receiver(v);
        trace.push(0);
        if let Some(t) = search(&next, v, trace) {
            return Some(t);
        }
        trace.pop();
    }
    for i in 0..2 {
        if w.senders[i] != Sp::Finished {
            let mut next = w.clone();
            next.step_sender(i);
            trace.push(1 + i as u8);
            if let Some(t) = search(&next, v, trace) {
                return Some(t);
            }
            trace.pop();
        }
    }
    None
}

/// The most loop passes the receiver makes in any schedule: how far below
/// `MAX_PASSES` the search stays, so a test can pin the bound's slack.
pub fn max_passes(v: Variant, senders: usize) -> u8 {
    fn walk(w: &World, v: Variant) -> u8 {
        let mut most = w.passes;
        if w.receiver_can_step() {
            let mut next = w.clone();
            next.step_receiver(v);
            most = most.max(walk(&next, v));
        }
        for i in 0..2 {
            if w.senders[i] != Sp::Finished {
                let mut next = w.clone();
                next.step_sender(i);
                most = most.max(walk(&next, v));
            }
        }
        most
    }
    walk(&World::new(senders), v)
}

/// The number of complete schedules the search walks, so a test can show
/// the space was explored rather than cut short.
pub fn schedules(v: Variant, senders: usize) -> u64 {
    fn count(w: &World, v: Variant) -> u64 {
        assert!(w.slack(), "the pass bound was reached");
        let mut n = 0;
        let mut any = false;
        if w.receiver_can_step() {
            any = true;
            let mut next = w.clone();
            next.step_receiver(v);
            n += count(&next, v);
        }
        for i in 0..2 {
            if w.senders[i] != Sp::Finished {
                any = true;
                let mut next = w.clone();
                next.step_sender(i);
                n += count(&next, v);
            }
        }
        if any {
            n
        } else {
            1
        }
    }
    count(&World::new(senders), v)
}

#[cfg(kani)]
mod kani_harness {
    use super::*;

    /// Kani picks the actor at each step; the assertion is the same
    /// property the exhaustive search checks.
    #[kani::proof]
    #[kani::unwind(40)]
    fn no_receiver_sleeps_on_queued_mail() {
        let mut w = World::new(2);
        for _ in 0..36 {
            assert!(!w.stranded());
            assert!(w.slack());
            let pick: u8 = kani::any();
            kani::assume(pick < 3);
            match pick {
                0 if w.receiver_can_step() => w.step_receiver(Variant::Kernel),
                1 | 2 if w.senders[(pick - 1) as usize] != Sp::Finished => {
                    w.step_sender((pick - 1) as usize)
                }
                _ => {}
            }
        }
        assert!(!w.stranded());
        assert!(w.slack());
    }
}
