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

//! Random sequences of the capability table's operations, held to a small
//! model written apart from the core: copy and mint (derive), move, delete,
//! revoke, transfer over an endpoint, and a whole table closed and opened
//! again, in random order, by four processes. The model keeps, for each slot,
//! the object, kind, rights, badge and parent; after every operation each
//! slot of the core must be the model's, each table step must end as the
//! model says it does (done, or refused for the reason the model gives), a
//! transfer must land exactly when the model says it can, and the state must
//! be whole (invariants.rs). Run on one thread, and on eight that share the
//! one lock as the kernel's calls do.

use std::sync::{Arc, Mutex};
use std::thread;

use super::core_rule::ipc::{Msg, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND};
use super::core_rule::life::{close, open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{give_up, poll, receive, send, Now, Polled};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, Cap, CapError, Handle, Pid, KIND_ENDPOINT, KIND_NOTIFICATION};

const PIDS: Pid = 4;
const SLOTS: usize = 12;
/// Each process's port (an endpoint it receives on), its notification, and
/// a Send and Grant copy of the port of the process after it.
const PORT: Handle = 1;
const NOTE: Handle = 2;
const PEER: Handle = 3;

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

fn tid(p: Pid) -> Pid {
    10 * p
}

fn peer_of(p: Pid) -> Pid {
    p % PIDS + 1
}

/// One slot as the model keeps it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct M {
    obj: u64,
    kind: u8,
    rights: u16,
    badge: u64,
    parent: Option<(Pid, Handle)>,
}

fn seen(k: &Cap) -> M {
    M {
        obj: k.object,
        kind: k.kind,
        rights: k.rights,
        badge: k.badge,
        parent: k.parent.map(|s| (s.pid, s.handle)),
    }
}

/// The model: a table of slots per pid, live or not. Its rules are those
/// the object model states (Formal.Cap): a derived capability is its source
/// with rights narrowed and the source its parent; a moved one takes its
/// children with it; a deleted one leaves its children to its parent; a
/// revoke clears everything below a slot in every table; a transfer lands a
/// copy whose parent is the slot it came from; a closed table deletes each
/// slot in turn.
struct Model {
    t: Vec<Vec<Option<M>>>,
    live: Vec<bool>,
}

impl Model {
    fn new() -> Model {
        Model {
            t: vec![vec![None; SLOTS]; PIDS as usize + 1],
            live: vec![false; PIDS as usize + 1],
        }
    }

    fn ok(&self, h: Handle) -> bool {
        h != 0 && (h as usize) < SLOTS
    }

    fn get(&self, p: Pid, h: Handle) -> Option<M> {
        self.t[p as usize][h as usize]
    }

    fn relink(&mut self, from: (Pid, Handle), to: Option<(Pid, Handle)>) {
        for row in &mut self.t {
            for s in row.iter_mut().flatten() {
                if s.parent == Some(from) {
                    s.parent = to;
                }
            }
        }
    }

    fn step(&mut self, p: Pid, call: Call) -> Result<(), CapError> {
        if p as usize >= self.live.len() || !self.live[p as usize] {
            return Err(CapError::NoCaller);
        }
        match call {
            Call::Copy { src, dst, rights } => self.derive(p, src, dst, rights, None),
            Call::Mint { src, dst, rights, badge } => self.derive(p, src, dst, rights, Some(badge)),
            Call::Move { src, dst } => {
                if !self.ok(src) || !self.ok(dst) || src == dst {
                    return Err(CapError::BadHandle);
                }
                let k = self.get(p, src).ok_or(CapError::Empty)?;
                if self.get(p, dst).is_some() {
                    return Err(CapError::Occupied);
                }
                self.t[p as usize][dst as usize] = Some(k);
                self.t[p as usize][src as usize] = None;
                self.relink((p, src), Some((p, dst)));
                Ok(())
            }
            Call::Delete { slot } => {
                if !self.ok(slot) {
                    return Err(CapError::BadHandle);
                }
                let k = self.get(p, slot).ok_or(CapError::Empty)?;
                self.delete(p, slot, k);
                Ok(())
            }
            Call::Revoke { slot } => {
                if !self.ok(slot) {
                    return Err(CapError::BadHandle);
                }
                self.get(p, slot).ok_or(CapError::Empty)?;
                self.revoke((p, slot));
                Ok(())
            }
        }
    }

    fn derive(
        &mut self,
        p: Pid,
        src: Handle,
        dst: Handle,
        rights: u16,
        badge: Option<u64>,
    ) -> Result<(), CapError> {
        if !self.ok(src) || !self.ok(dst) || src == dst {
            return Err(CapError::BadHandle);
        }
        let k = self.get(p, src).ok_or(CapError::Empty)?;
        if self.get(p, dst).is_some() {
            return Err(CapError::Occupied);
        }
        if rights & !k.rights != 0 {
            return Err(CapError::RightsGrow);
        }
        let badge = match badge {
            None => k.badge,
            Some(_) if k.badge != 0 => return Err(CapError::AlreadyBadged),
            Some(b) => b,
        };
        self.t[p as usize][dst as usize] = Some(M { rights, badge, parent: Some((p, src)), ..k });
        Ok(())
    }

    fn delete(&mut self, p: Pid, h: Handle, k: M) {
        self.relink((p, h), k.parent);
        self.t[p as usize][h as usize] = None;
    }

    /// Everything below `at`, in every table, cleared; `at` stays.
    fn revoke(&mut self, at: (Pid, Handle)) {
        let mut below = vec![at];
        let mut i = 0;
        while i < below.len() {
            let a = below[i];
            for (q, row) in self.t.iter().enumerate() {
                for (h, s) in row.iter().enumerate() {
                    if s.is_some_and(|s| s.parent == Some(a)) {
                        below.push((q as Pid, h as Handle));
                    }
                }
            }
            i += 1;
        }
        for &(q, h) in &below[1..] {
            self.t[q as usize][h as usize] = None;
        }
    }

    fn close(&mut self, p: Pid) {
        for h in 1..SLOTS as Handle {
            if let Some(k) = self.get(p, h) {
                self.delete(p, h, k);
            }
        }
        self.live[p as usize] = false;
    }
}

struct World {
    h: Held,
    m: Model,
    keys: Vec<usize>,
    did: Did,
}

/// What a run did, so a run whose operations were all refused cannot pass.
#[derive(Default, Debug)]
struct Did {
    derived: usize,
    moved_with_children: usize,
    deleted_with_children: usize,
    revoked_some: usize,
    landed: usize,
    closed: usize,
}

impl Did {
    fn add(&mut self, o: &Did) {
        self.derived += o.derived;
        self.moved_with_children += o.moved_with_children;
        self.deleted_with_children += o.deleted_with_children;
        self.revoked_some += o.revoked_some;
        self.landed += o.landed;
        self.closed += o.closed;
    }
}

impl World {
    fn new() -> World {
        let mut w = World {
            h: Held::new(0, 0),
            m: Model::new(),
            keys: vec![0; PIDS as usize + 1],
            did: Did::default(),
        };
        for p in 1..=PIDS {
            w.start(p);
        }
        for p in 1..=PIDS {
            w.peer(p);
        }
        w
    }

    /// Open `p` with a new key, its thread, and make its port and notification.
    fn start(&mut self, p: Pid) {
        self.keys[p as usize] += 0x1_0000 + p as usize;
        let k = self.keys[p as usize];
        open(&mut self.h, p, k, 1 << CLASS_IPC, SLOTS);
        join(&mut self.h, p, k, tid(p));
        self.m.live[p as usize] = true;
        self.m.t[p as usize] = vec![None; SLOTS];
        for (at, kind) in [(PORT, KIND_ENDPOINT), (NOTE, KIND_NOTIFICATION)] {
            make(&mut self.h, p, k, kind, at).expect("room for its own objects");
            let c = self.h.tables[p as usize].slots[at as usize].expect("made");
            self.m.t[p as usize][at as usize] = Some(seen(&c));
        }
    }

    /// A Send and Grant copy of the port of the process after `p`, at PEER,
    /// when that port is where it was made and PEER is free; set by hand as
    /// a spawn hands a capability over, with no parent.
    fn peer(&mut self, p: Pid) {
        let q = peer_of(p);
        let Some(port) = self.h.tables[q as usize].slots[PORT as usize] else { return };
        if port.kind != KIND_ENDPOINT || self.h.tables[p as usize].slots[PEER as usize].is_some() {
            return;
        }
        let c = Cap { rights: RIGHT_SEND | RIGHT_GRANT, badge: 0, parent: None, ..port };
        self.h.tables[p as usize].slots[PEER as usize] = Some(c);
        super::core_rule::links::rebuild(&mut self.h.tables);
        self.m.t[p as usize][PEER as usize] = Some(seen(&c));
    }

    /// Whether the model and the core hold the same in every slot.
    fn same(&self) -> Result<(), String> {
        for p in 1..=PIDS as usize {
            let t = &self.h.tables[p];
            for h in 1..SLOTS {
                let core =
                    if t.live { t.slots.get(h).copied().flatten().map(|k| seen(&k)) } else { None };
                if core != self.m.t[p][h] {
                    return Err(format!(
                        "pid {p} slot {h}: core {core:?}, model {:?}",
                        self.m.t[p][h]
                    ));
                }
            }
        }
        Ok(())
    }

    /// Carry the capability at `p` slot `c` to the process after it, into
    /// its slot `land`: its thread waits on its port, `p` sends through PEER.
    fn transfer(&mut self, p: Pid, c: Handle, land: Handle) -> Result<(), String> {
        let q = peer_of(p);
        let (kp, kq) = (self.keys[p as usize], self.keys[q as usize]);
        let waits =
            matches!(receive(&mut self.h, q, kq, tid(q), PORT, land), Ok(g) if g.now == Now::Wait);
        // The model's word: a receiver waits on the endpoint PEER names, p
        // holds it with Send and Grant, the capability is there, and the
        // landing slot is free.
        let e = self.m.get(p, PEER);
        let port = self.m.get(q, PORT);
        let can = waits
            && self.m.live[p as usize]
            && e.is_some_and(|e| {
                e.kind == KIND_ENDPOINT
                    && e.rights & (RIGHT_SEND | RIGHT_GRANT) == RIGHT_SEND | RIGHT_GRANT
                    && port.is_some_and(|port| port.obj == e.obj && port.rights & RIGHT_RECV != 0)
            })
            && self.m.ok(c)
            && self.m.get(p, c).is_some()
            && self.m.ok(land)
            && self.m.get(q, land).is_none();
        let sent = send(&mut self.h, p, kp, tid(p), PEER, Msg::EMPTY, false, c);
        let landed = sent.is_ok();
        if waits {
            match poll(&mut self.h, q, kq, tid(q)) {
                Polled::Pending => {
                    let _ = give_up(&mut self.h, q, kq, tid(q));
                }
                Polled::Done(_) | Polled::Cancelled => {}
            }
        }
        if landed != can {
            return Err(format!("transfer {p}:{c} to {q}:{land}: core {sent:?}, model says {can}"));
        }
        if can {
            self.did.landed += 1;
            let k = self.m.get(p, c).expect("checked");
            self.m.t[q as usize][land as usize] = Some(M { parent: Some((p, c)), ..k });
        }
        Ok(())
    }

    /// A slot of `p`: two times in three one that holds a capability (or,
    /// with `empty`, one that does not), when there is one; else any handle,
    /// 0 and past the end included.
    fn at(&self, r: &mut Rng, p: Pid, empty: bool) -> Handle {
        if (p as usize) < self.m.t.len() && r.next(3) != 0 {
            let fit: Vec<Handle> = (1..SLOTS as Handle)
                .filter(|&h| self.m.t[p as usize][h as usize].is_some() != empty)
                .collect();
            if !fit.is_empty() {
                return fit[r.next(fit.len())];
            }
        }
        r.next(SLOTS + 1) as Handle
    }

    fn children(&self, at: (Pid, Handle)) -> usize {
        self.m.t.iter().flatten().flatten().filter(|s| s.parent == Some(at)).count()
    }

    fn held(&self) -> usize {
        self.m.t.iter().flatten().flatten().count()
    }

    /// One random operation on the core and the model; what differs.
    fn op(&mut self, r: &mut Rng) -> Result<String, String> {
        let p = 1 + r.next(PIDS as usize + 1) as Pid;
        let rights = r.next(8) as u16;
        let (full, free) = (self.at(r, p, false), self.at(r, p, true));
        let call = match r.next(36) {
            0..=6 => Call::Copy { src: full, dst: free, rights },
            7..=9 => Call::Mint { src: full, dst: free, rights, badge: 1 + r.next(3) as u64 },
            10..=15 => Call::Move { src: full, dst: free },
            16..=21 => Call::Delete { slot: full },
            22..=25 => Call::Revoke { slot: full },
            26..=34 if p <= PIDS => {
                // A capability is always named: handle 0 sends none.
                let c = if full == 0 { 1 } else { full };
                let land = self.at(r, peer_of(p), true);
                self.transfer(p, c, land)?;
                return Ok(format!("transfer {p}:{c} -> :{land}"));
            }
            _ if p <= PIDS => {
                close(&mut self.h, p, self.keys[p as usize]);
                self.m.close(p);
                self.start(p);
                self.peer(p);
                for q in 1..=PIDS {
                    if peer_of(q) == p {
                        self.peer(q);
                    }
                }
                self.did.closed += 1;
                return Ok(format!("close and open {p}"));
            }
            _ => Call::Delete { slot: full },
        };
        let key = if p <= PIDS { self.keys[p as usize] } else { 0x77 };
        let (kids, before) = match call {
            Call::Move { src, .. } if p <= PIDS && (src as usize) < SLOTS => {
                (self.children((p, src)), 0)
            }
            Call::Delete { slot } if p <= PIDS && (slot as usize) < SLOTS => {
                (self.children((p, slot)), 0)
            }
            _ => (0, self.held()),
        };
        let core = run(&mut self.h, p, key, call);
        let model = self.m.step(p, call).map_err(Refused::Cap);
        if core != model {
            return Err(format!("{p} {call:?}: core {core:?}, model {model:?}"));
        }
        if core.is_ok() {
            match call {
                Call::Copy { .. } | Call::Mint { .. } => self.did.derived += 1,
                Call::Move { .. } if kids > 0 => self.did.moved_with_children += 1,
                Call::Delete { .. } if kids > 0 => self.did.deleted_with_children += 1,
                Call::Revoke { .. } if self.held() < before => self.did.revoked_some += 1,
                _ => {}
            }
        }
        Ok(format!("{p} {call:?}: {core:?}"))
    }
}

/// Each kind of operation did its work often enough to be tested.
fn enough(d: &Did, per: usize) {
    assert!(d.derived >= 40 * per, "{d:?}");
    assert!(d.moved_with_children >= 5 * per, "{d:?}");
    assert!(d.deleted_with_children >= 5 * per, "{d:?}");
    assert!(d.revoked_some >= 5 * per, "{d:?}");
    assert!(d.landed >= 20 * per, "{d:?}");
    assert!(d.closed >= 5 * per, "{d:?}");
}

fn check(w: &World, what: &str) -> Result<(), String> {
    w.same().map_err(|e| format!("after {what}: {e}"))?;
    let bad = super::invariants::broken(&w.h);
    if !bad.is_empty() {
        return Err(format!("after {what}: {bad:?}"));
    }
    Ok(())
}

#[test]
fn random_table_operations_on_one_thread_do_what_the_model_does() {
    let (mut done, mut did) = (0, Did::default());
    for seed in 1..=60u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut w = World::new();
        check(&w, "the start").unwrap();
        for n in 0..400 {
            let what = w.op(&mut r).unwrap_or_else(|e| panic!("seed {seed} op {n}: {e}"));
            check(&w, &what).unwrap_or_else(|e| panic!("seed {seed} op {n}: {e}"));
            done += 1;
        }
        did.add(&w.did);
    }
    assert_eq!(done, 24_000);
    println!("{did:?}");
    enough(&did, 10);
}

#[test]
fn random_table_operations_on_eight_threads_do_what_the_model_does() {
    let w = Arc::new(Mutex::new(World::new()));
    let workers: Vec<_> = (0..8u64)
        .map(|t| {
            let w = Arc::clone(&w);
            thread::spawn(move || {
                let mut r = Rng((t + 1).wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
                for n in 0..3_000 {
                    let mut g = w.lock().unwrap();
                    let what = g.op(&mut r).map_err(|e| format!("thread {t} op {n}: {e}"))?;
                    check(&g, &what).map_err(|e| format!("thread {t} op {n}: {e}"))?;
                }
                Ok::<(), String>(())
            })
        })
        .collect();
    for (t, h) in workers.into_iter().enumerate() {
        h.join().expect("a worker panicked").unwrap_or_else(|e| panic!("worker {t}: {e}"));
    }
    let g = w.lock().unwrap();
    println!("{:?}", g.did);
    enough(&g.did, 10);
}

/// The model is not the core read back: it refuses what the core refuses
/// for reasons of its own, and its revoke reaches into every table.
#[test]
fn the_model_reaches_through_tables_on_its_own() {
    let mut m = Model::new();
    m.live[1] = true;
    m.live[2] = true;
    let root = M { obj: 9, kind: KIND_ENDPOINT, rights: 7, badge: 0, parent: None };
    m.t[1][1] = Some(root);
    m.t[2][4] = Some(M { parent: Some((1, 1)), ..root });
    m.t[2][5] = Some(M { parent: Some((2, 4)), ..root });
    assert_eq!(m.step(1, Call::Copy { src: 1, dst: 2, rights: 8 }), Err(CapError::RightsGrow));
    m.revoke((1, 1));
    assert!(m.t[2][4].is_none() && m.t[2][5].is_none() && m.t[1][1].is_some());
}
