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

//! A hundred short processes at once, half of them killed mid-run, held to
//! a model of their calls written apart from the core. Each process opens
//! an endpoint it receives on and a notification it waits on, and holds a
//! Send copy of the endpoint and a Signal copy of the notification of the
//! process after it, in a ring. Its thread sends, calls, receives, replies,
//! waits, signals, polls and gives up in random order. Fifty die at a
//! random turn, whatever their thread is inside; the rest exit once their
//! thread is inside nothing. Every call must end as the model says (who
//! receives, who is woken, what a poll finds), every death must release
//! exactly the threads the model says (a caller whose call the dead process
//! took finds it cancelled, and is woken), a reply owed to a dead caller is
//! refused, and once all hundred have gone, past a sweep, no handle, object,
//! waiter, queued thread, owed reply, kept message, member or object count
//! is left. Run on one thread, and on eight that share the one lock, each
//! driving its own processes and kept within a few turns of the others.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::thread;

use super::core_rule::ipc::{Msg, RIGHT_SEND, RIGHT_SIGNAL};
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::{released, signal, wait};
use super::core_rule::rendezvous::{give_up, poll, receive, reply, send, Got, Now, Polled, Went};
use super::core_rule::sweep::sweep;
use super::core_rule::{Handle, Pid, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};

const N: Pid = 100;
const EP: Handle = 1;
const NOTE: Handle = 2;
const PEER_EP: Handle = 3;
const PEER_NOTE: Handle = 4;

fn tid(p: Pid) -> Pid {
    1000 + p
}
fn peer(p: Pid) -> Pid {
    p % N + 1
}
fn key(generation: usize, p: Pid) -> usize {
    0xE000_0000 + generation * 1000 + p as usize
}

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// What a thread is inside, as the model keeps it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum In {
    Send {
        obj: u64,
    },
    Call {
        obj: u64,
    },
    /// Its call was taken by `server`, which owes the answer.
    Taken {
        server: Pid,
    },
    Recv {
        obj: u64,
    },
}

/// How a finished call ends when its thread looks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Out {
    /// The message: who it came from and its first word; None for a send.
    Done(Option<(Pid, u64)>),
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Wait {
    No,
    Listed(u64),
    Woken(u64),
}

#[derive(Clone, Copy, Debug)]
struct Th {
    live: bool,
    inside: Option<In>,
    ready: Option<Out>,
    owes: Option<Pid>,
    note: Wait,
    /// Turns left before it exits; a killed one is killed at `kill_at`.
    left: usize,
    kill_at: Option<usize>,
    turn: usize,
}

#[derive(Clone, Copy, Debug)]
enum Who {
    Sender { t: Pid, call: bool, word: u64 },
    Receiver { t: Pid },
}

#[derive(Default, Debug)]
struct Did {
    delivered: usize,
    took: usize,
    replied: usize,
    signalled_awake: usize,
    killed_inside: usize,
    killed_owing: usize,
    released_callers: usize,
    refused_dead_reply: usize,
    gave_up: usize,
    ended_peer: usize,
}

struct World {
    h: Held,
    generation: usize,
    th: HashMap<Pid, Th>,
    /// Each endpoint's waiting threads, first to block first.
    q: HashMap<u64, VecDeque<Who>>,
    /// Each notification's pending bits and listed threads, in listing order.
    notes: HashMap<u64, (u64, Vec<Pid>)>,
    /// The process whose endpoint or notification each object is.
    owner: HashMap<u64, Pid>,
    word: u64,
    did: Did,
    /// How many workers have driven their processes to the end, all generations.
    ended: usize,
    /// Each worker's turns this generation; usize::MAX once it is done.
    pace: Vec<usize>,
}

fn msg(word: u64) -> Msg {
    let mut m = Msg::EMPTY;
    m.words[0] = word;
    m.len = 1;
    m
}

fn got(g: Option<Got>) -> Option<(Pid, u64)> {
    g.map(|g| (g.d.from, g.d.msg.words[0]))
}

impl World {
    fn new() -> World {
        World {
            h: Held::new(0, 0),
            generation: 0,
            th: HashMap::new(),
            q: HashMap::new(),
            notes: HashMap::new(),
            owner: HashMap::new(),
            word: 1,
            did: Did::default(),
            ended: 0,
            pace: Vec::new(),
        }
    }

    fn obj(&self, p: Pid, h: Handle) -> u64 {
        self.h.tables[p as usize].slots[h as usize].unwrap().object
    }

    fn pid_of(t: Pid) -> Pid {
        t - 1000
    }

    /// Open all hundred, each with its endpoint and notification, then hand
    /// each the copies of the next one's; `rng` picks the fifty to kill and when.
    fn start(&mut self, rng: &mut Rng, workers: usize) {
        self.generation += 1;
        self.pace = vec![0; workers];
        self.q.clear();
        self.notes.clear();
        self.owner.clear();
        self.th.clear();
        let g = self.generation;
        for p in 1..=N {
            open(&mut self.h, p, key(g, p), 1 << CLASS_IPC, 8);
            join(&mut self.h, p, key(g, p), tid(p));
            let e = make(&mut self.h, p, key(g, p), KIND_ENDPOINT, EP).unwrap();
            let n = make(&mut self.h, p, key(g, p), KIND_NOTIFICATION, NOTE).unwrap();
            self.owner.insert(e, p);
            self.owner.insert(n, p);
            self.q.insert(e, VecDeque::new());
            self.notes.insert(n, (0, Vec::new()));
        }
        for p in 1..=N {
            let q = peer(p);
            for (from, to, rights) in [(EP, PEER_EP, RIGHT_SEND), (NOTE, PEER_NOTE, RIGHT_SIGNAL)] {
                let mut cap = self.h.tables[q as usize].slots[from as usize].unwrap();
                cap.rights = rights;
                cap.parent = Some(SlotRef { pid: q, handle: from });
                self.h.tables[p as usize].slots[to as usize] = Some(cap);
            }
        }
        super::core_rule::links::rebuild(&mut self.h.tables);
        let mut doomed: Vec<Pid> = (1..=N).collect();
        for i in (1..doomed.len()).rev() {
            doomed.swap(i, rng.next(i + 1));
        }
        doomed.truncate(N as usize / 2);
        for p in 1..=N {
            let left = 20 + rng.next(60);
            let kill_at = doomed.contains(&p).then(|| 1 + rng.next(left));
            let t = Th {
                live: true,
                inside: None,
                ready: None,
                owes: None,
                note: Wait::No,
                left,
                kill_at,
                turn: 0,
            };
            self.th.insert(tid(p), t);
        }
    }

    /// One turn of process `p`'s thread; false once the process has gone.
    fn turn(&mut self, p: Pid, rng: &mut Rng) -> bool {
        let t = tid(p);
        let mut me = self.th[&t];
        if !me.live {
            return false;
        }
        me.turn += 1;
        self.th.get_mut(&t).unwrap().turn = me.turn;
        if me.kill_at == Some(me.turn) {
            self.die(p);
            return false;
        }
        if me.inside.is_some() {
            self.look(p, rng);
        } else if me.owes.is_some() {
            self.answer(p);
        } else if let Wait::Woken(_) = me.note {
            self.wait_again(p);
        } else if me.turn >= me.left && me.kill_at.is_none() {
            self.die(p);
            return false;
        } else if let Wait::Listed(_) = me.note {
            // Asleep until a signal wakes it.
        } else {
            self.act(p, rng);
        }
        true
    }

    fn word(&mut self) -> u64 {
        self.word += 1;
        self.word
    }

    fn act(&mut self, p: Pid, rng: &mut Rng) {
        let t = tid(p);
        let (k, g) = (key(self.generation, p), p);
        match rng.next(14) {
            r @ 0..=5 => {
                let call = r >= 3;
                let obj = self.obj(p, PEER_EP);
                let word = self.word();
                let went = send(&mut self.h, g, k, t, PEER_EP, msg(word), call, 0).unwrap();
                let q = self.q.get_mut(&obj).unwrap();
                let want = match q.front() {
                    Some(Who::Receiver { t: r }) => {
                        let r = *r;
                        q.pop_front();
                        let rt = self.th.get_mut(&r).unwrap();
                        rt.ready = Some(Out::Done(Some((t, word))));
                        self.did.delivered += 1;
                        if call {
                            rt.owes = Some(t);
                            self.th.get_mut(&t).unwrap().inside = Some(In::Taken { server: r });
                            Went { now: Now::Wait, wake: Some(r) }
                        } else {
                            Went { now: Now::Done(None), wake: Some(r) }
                        }
                    }
                    _ => {
                        q.push_back(Who::Sender { t, call, word });
                        self.th.get_mut(&t).unwrap().inside =
                            Some(if call { In::Call { obj } } else { In::Send { obj } });
                        Went { now: Now::Wait, wake: None }
                    }
                };
                assert_eq!(went, want, "pid {p} send call={call}");
            }
            6..=9 => {
                let obj = self.obj(p, EP);
                let went = receive(&mut self.h, g, k, t, EP, 0).unwrap();
                let q = self.q.get_mut(&obj).unwrap();
                match q.front() {
                    Some(Who::Sender { t: s, call, word }) => {
                        let (s, call, word) = (*s, *call, *word);
                        q.pop_front();
                        self.did.took += 1;
                        let st = self.th.get_mut(&s).unwrap();
                        let wake = if call {
                            st.inside = Some(In::Taken { server: t });
                            self.th.get_mut(&t).unwrap().owes = Some(s);
                            None
                        } else {
                            st.ready = Some(Out::Done(None));
                            Some(s)
                        };
                        assert_eq!(went.wake, wake, "pid {p} receive wake");
                        let Now::Done(g) = went.now else { panic!("pid {p} receive blocked") };
                        assert_eq!(got(g), Some((s, word)), "pid {p} received");
                    }
                    _ => {
                        q.push_back(Who::Receiver { t });
                        self.th.get_mut(&t).unwrap().inside = Some(In::Recv { obj });
                        assert_eq!(went, Went { now: Now::Wait, wake: None }, "pid {p} receive");
                    }
                }
            }
            10..=11 => {
                let obj = self.obj(p, NOTE);
                self.wait_on(p, obj);
            }
            _ => {
                let obj = self.obj(p, PEER_NOTE);
                let bit = 1u64 << (p % 64);
                let woken = signal(&mut self.h, g, k, t, PEER_NOTE, bit).unwrap();
                let n = self.notes.get_mut(&obj).unwrap();
                n.0 |= bit;
                let want = core::mem::take(&mut n.1);
                for w in &want {
                    self.th.get_mut(w).unwrap().note = Wait::Woken(obj);
                    self.did.signalled_awake += 1;
                }
                assert_eq!(woken, want, "pid {p} signal woke");
            }
        }
    }

    fn wait_on(&mut self, p: Pid, obj: u64) {
        let t = tid(p);
        let bits = wait(&mut self.h, p, key(self.generation, p), t, NOTE, true).unwrap();
        let n = self.notes.get_mut(&obj).unwrap();
        assert_eq!(bits, n.0, "pid {p} wait took");
        n.0 = 0;
        let me = self.th.get_mut(&t).unwrap();
        if bits == 0 {
            n.1.push(t);
            me.note = Wait::Listed(obj);
        } else {
            me.note = Wait::No;
        }
    }

    fn wait_again(&mut self, p: Pid) {
        let Wait::Woken(obj) = self.th[&tid(p)].note else { unreachable!() };
        self.wait_on(p, obj);
    }

    fn answer(&mut self, p: Pid) {
        let t = tid(p);
        let c = self.th.get_mut(&t).unwrap().owes.take().unwrap();
        let word = self.word();
        let r = reply(&mut self.h, p, key(self.generation, p), t, msg(word));
        assert_eq!(r.ok(), Some(Some(c)), "pid {p} reply");
        let ct = self.th.get_mut(&c).unwrap();
        assert_eq!(ct.inside, Some(In::Taken { server: t }));
        ct.ready = Some(Out::Done(Some((t, word))));
        self.did.replied += 1;
    }

    /// A blocked thread looks: it polls, or, now and then and when it
    /// is about to exit, gives up.
    fn look(&mut self, p: Pid, rng: &mut Rng) {
        let t = tid(p);
        let me = self.th[&t];
        let late = me.turn >= me.left + 40;
        if !late && me.ready.is_none() && rng.next(8) != 0 {
            return;
        }
        let quit = late || rng.next(10) == 0;
        let seen = if quit {
            give_up(&mut self.h, p, key(self.generation, p), t)
        } else {
            poll(&mut self.h, p, key(self.generation, p), t)
        };
        match me.ready {
            Some(Out::Done(Some(w))) => {
                let Polled::Done(g) = seen else { panic!("pid {p}: {seen:?}, not its message") };
                assert_eq!(got(g), Some(w), "pid {p} looked");
                assert_eq!(g.map(|g| g.landed), Some(0), "pid {p}: something landed");
            }
            Some(Out::Done(None)) => assert_eq!(seen, Polled::Done(None), "pid {p} send taken"),
            Some(Out::Cancelled) => assert_eq!(seen, Polled::Cancelled, "pid {p} cancelled"),
            None => assert_eq!(seen, Polled::Pending, "pid {p} inside {:?}", me.inside),
        }
        if me.ready.is_some() {
            let me = self.th.get_mut(&t).unwrap();
            me.inside = None;
            me.ready = None;
        } else if quit {
            self.did.gave_up += 1;
            if self.waits_on_ended(me.inside.unwrap()) {
                self.did.ended_peer += 1;
            }
            self.out_of(t);
        }
    }

    /// Whether a call waits on the endpoint of a process that ended.
    fn waits_on_ended(&self, inside: In) -> bool {
        match inside {
            In::Send { obj } | In::Call { obj } => !self.th[&tid(self.owner[&obj])].live,
            _ => false,
        }
    }

    /// The model of `abandon`: `t` taken out of the call it is inside.
    fn out_of(&mut self, t: Pid) {
        let me = self.th[&t];
        match me.inside {
            Some(In::Send { obj }) | Some(In::Call { obj }) | Some(In::Recv { obj }) => {
                let q = self.q.get_mut(&obj).unwrap();
                q.retain(
                    |w| !matches!(w, Who::Sender { t: s, .. } | Who::Receiver { t: s } if *s == t),
                );
            }
            Some(In::Taken { server }) => {
                let s = self.th.get_mut(&server).unwrap();
                if s.owes == Some(t) {
                    s.owes = None;
                }
            }
            None => {}
        }
        let me = self.th.get_mut(&t).unwrap();
        me.inside = None;
        me.ready = None;
    }

    /// `p` ends, its thread first, then its leader, which closes its table.
    fn die(&mut self, p: Pid) {
        let t = tid(p);
        let me = self.th[&t];
        if me.inside.is_some() {
            self.did.killed_inside += 1;
        }
        let server = match me.inside {
            Some(In::Taken { server }) => Some(server),
            _ => None,
        };
        self.out_of(t);
        if let Some(c) = me.owes {
            self.did.killed_owing += 1;
            self.th.get_mut(&c).unwrap().ready = Some(Out::Cancelled);
        }
        if let Wait::Listed(obj) = me.note {
            self.notes.get_mut(&obj).unwrap().1.retain(|&w| w != t);
        }
        let x = self.th.get_mut(&t).unwrap();
        x.live = false;
        x.owes = None;
        x.note = Wait::No;
        let k = key(self.generation, p);
        assert!(!leave(&mut self.h, p, k, t), "pid {p}: the thread's leaving closed the table");
        assert!(leave(&mut self.h, p, k, p), "pid {p}: the table did not close");
        let mut woke = released(&mut self.h);
        woke.sort_unstable();
        let mut want: Vec<Pid> = self
            .th
            .iter()
            .filter(|(_, x)| x.live && x.inside.is_some() && x.ready.is_some())
            .map(|(&w, _)| w)
            .collect();
        want.sort_unstable();
        assert_eq!(woke, want, "pid {p}: its death woke");
        if me.owes.is_some() {
            self.did.released_callers += 1;
        }
        assert!(
            !self.th.values().any(|x| x.live && x.owes == Some(t)),
            "pid {p}: the model has a live server owing it"
        );
        // A server that took this thread's call can no longer answer it.
        if let Some(s) = server {
            let sp = World::pid_of(s);
            if self.th[&s].live {
                assert!(
                    reply(&mut self.h, sp, key(self.generation, sp), s, Msg::EMPTY).is_err(),
                    "pid {p}: a reply reached it dead"
                );
                self.did.refused_dead_reply += 1;
            }
        }
        let gone = &self.h.tables[p as usize];
        assert!(gone.slots.iter().all(Option::is_none), "pid {p}: a handle is left");
        assert!(self.h.members[p as usize].is_empty(), "pid {p}: a member is left");
        assert!(self.h.waits.actor[t as usize].is_none(), "pid {p}: its thread is inside a call");
        assert!(self.h.ipc.reply_to[t as usize].is_none(), "pid {p}: it still owes a reply");
    }
}

#[derive(Debug, PartialEq)]
struct Count {
    handles: usize,
    objects: usize,
    charged: u32,
    inside: usize,
    listed: usize,
    via: usize,
    queued: usize,
    owed: usize,
    kept: usize,
    members: usize,
}

fn count(h: &mut Held) -> Count {
    sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
    Count {
        handles: h.tables.iter().map(|t| t.slots.iter().filter(|s| s.is_some()).count()).sum(),
        objects: h.objects.used.iter().filter(|&&u| u).count(),
        charged: (0..=N).map(|p| h.quota.of(p)).sum(),
        inside: h.waits.actor.iter().filter(|a| a.is_some()).count(),
        listed: h.waits.note.iter().map(Vec::len).sum(),
        via: h.waits.via.iter().filter(|v| v.is_some()).count(),
        queued: h.ipc.queues.iter().filter(|q| q.head.is_some()).count(),
        owed: h.ipc.reply_to.iter().filter(|r| r.is_some()).count(),
        kept: h.ipc.inbox.iter().filter(|m| m.is_some()).count(),
        members: h.members.iter().map(Vec::len).sum(),
    }
}

const NOTHING: Count = Count {
    handles: 0,
    objects: 0,
    charged: 0,
    inside: 0,
    listed: 0,
    via: 0,
    queued: 0,
    owed: 0,
    kept: 0,
    members: 0,
};

fn settled(w: &mut World, at: &str) {
    let bad = super::invariants::broken(&w.h);
    assert!(bad.is_empty(), "{at}: {bad:?}");
}

/// How many turns a worker may run ahead of the slowest one still driving,
/// so the processes of all of them live at once whatever the scheduler does.
const AHEAD: usize = 8;

/// Every process of `mine`, driven by worker `wk`, takes turns until all
/// have gone.
fn drive(world: &Mutex<World>, wk: usize, mine: &[Pid], rng: &mut Rng) {
    let mut live: Vec<Pid> = mine.to_vec();
    while !live.is_empty() {
        let i = rng.next(live.len());
        until(world, |w| w.pace[wk] <= w.pace.iter().min().copied().unwrap_or(0) + AHEAD);
        let mut w = world.lock().unwrap();
        w.pace[wk] += 1;
        if !w.turn(live[i], rng) {
            live.swap_remove(i);
        }
        if rng.next(500) == 0 {
            settled(&mut w, "a turn");
        }
    }
    // Done for this generation: it holds back no other worker.
    world.lock().unwrap().pace[wk] = usize::MAX;
}

/// Wait, a lock at a time, until `ready` holds. A worker that panicked
/// poisons the lock, so the others fail here rather than wait on forever.
fn until(world: &Mutex<World>, ready: impl Fn(&World) -> bool) {
    while !ready(&world.lock().unwrap()) {
        thread::yield_now();
    }
}

fn enough(w: &World) {
    let d = &w.did;
    let floors = [
        ("delivered", d.delivered, 3_000),
        ("took", d.took, 3_000),
        ("replied", d.replied, 2_500),
        ("signalled awake", d.signalled_awake, 500),
        ("killed inside a call", d.killed_inside, 10_000),
        ("killed owing a reply", d.killed_owing, 50),
        ("refused a dead caller's reply", d.refused_dead_reply, 100),
        ("gave up", d.gave_up, 15_000),
        ("gave up waiting on an ended process", d.ended_peer, 5_000),
    ];
    for (what, n, floor) in floors {
        assert!(n >= floor, "{what}: {n}, under {floor}");
    }
}

const GENERATIONS: usize = 400;

#[test]
fn a_hundred_processes_half_killed_on_one_thread_free_all_and_strand_no_partner() {
    let world = Mutex::new(World::new());
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let all: Vec<Pid> = (1..=N).collect();
    for g in 0..GENERATIONS {
        world.lock().unwrap().start(&mut rng, 1);
        drive(&world, 0, &all, &mut rng);
        let mut w = world.lock().unwrap();
        settled(&mut w, "the end");
        assert_eq!(count(&mut w.h), NOTHING, "generation {g} left something");
    }
    let w = world.lock().unwrap();
    enough(&w);
}

const WORKERS: usize = 8;

#[test]
fn a_hundred_processes_half_killed_on_eight_threads_free_all_and_strand_no_partner() {
    let world = Arc::new(Mutex::new(World::new()));
    let workers: Vec<_> = (0..WORKERS)
        .map(|wk| {
            let world = world.clone();
            thread::spawn(move || {
                let mut rng = Rng(0xD1B5_4A32_D192_ED03 ^ ((wk as u64 + 1) * 0x2545_F491));
                let mine: Vec<Pid> = (1..=N).filter(|p| *p as usize % WORKERS == wk).collect();
                for g in 0..GENERATIONS {
                    if wk == 0 {
                        // Every worker ended the generation before: check, then start the next.
                        until(&world, |w| w.ended == WORKERS * g);
                        let mut w = world.lock().unwrap();
                        if g > 0 {
                            settled(&mut w, "the end");
                            assert_eq!(count(&mut w.h), NOTHING, "generation {g} left something");
                        }
                        w.start(&mut rng, WORKERS);
                    }
                    until(&world, |w| w.generation == g + 1);
                    drive(&world, wk, &mine, &mut rng);
                    world.lock().unwrap().ended += 1;
                }
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    let mut w = world.lock().unwrap();
    settled(&mut w, "the end");
    assert_eq!(count(&mut w.h), NOTHING, "the last generation left something");
    enough(&w);
}
