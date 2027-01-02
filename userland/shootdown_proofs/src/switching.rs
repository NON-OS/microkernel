// NONOS Operating System (AGPL-3.0-or-later)
//! One round for a page of a process, and CPUs that leave the process and come
//! back to it while the round runs, in every order.
//!
//! A CPU records the address space it is going to before it loads the root of
//! it (`address_space/switch.rs`), and `select` targets those recorded for
//! the space of the round (`shootdown/eligible.rs`).

use std::collections::HashSet;

/// The CPUs beside the one that runs the round.
const PEERS: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct Machine {
    /// Entries carry the ASID and outlive a load of the root.
    pub tagged: bool,
    /// The invalidation of the originator reaches every TLB.
    pub reaches_all: bool,
    /// A CPU records the space before it loads the root.
    pub recorded_first: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum At {
    /// Recorded for another space, whose root is loaded.
    Away,
    /// Between the two steps of coming back.
    Coming,
    /// In the space, and recorded for it.
    In,
    /// Recorded for another space, with the old root still loaded.
    Leaving,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Peer {
    at: At,
    /// What its TLB holds for the page: whether the entry is the old one.
    old: Option<bool>,
    asked: bool,
}

/// The originator: 0 before the write, 1 before its invalidation, then one
/// step for each peer `select` reads, then the wait and the return.
const WAIT: usize = 2 + PEERS;
const RETURNED: usize = WAIT + 1;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct State {
    step: usize,
    peers: [Peer; PEERS],
}

fn originator(s: &State, m: &Machine) -> Option<State> {
    let mut t = *s;
    match s.step {
        1 if m.reaches_all => t.peers.iter_mut().for_each(|p| p.old = None),
        WAIT if s.peers.iter().any(|p| p.asked) => return None,
        RETURNED => return None,
        step if (2..WAIT).contains(&step) => {
            let p = &mut t.peers[step - 2];
            p.asked = p.at == At::In || p.at == At::Coming && m.recorded_first;
        }
        _ => {}
    }
    t.step += 1;
    Some(t)
}

fn peer(p: Peer, written: bool, m: &Machine) -> Vec<Peer> {
    // A load of the root drops what is not tagged.
    let loaded = if m.tagged { p.old } else { None };
    let mut out = vec![match p.at {
        At::Away => {
            Peer { at: At::Coming, old: if m.recorded_first { p.old } else { loaded }, ..p }
        }
        At::Coming => Peer { at: At::In, old: if m.recorded_first { loaded } else { p.old }, ..p },
        At::In => Peer { at: At::Leaving, ..p },
        At::Leaving => Peer { at: At::Away, old: loaded, ..p },
    }];
    let root_loaded = match p.at {
        At::In | At::Leaving => true,
        At::Coming => !m.recorded_first,
        At::Away => false,
    };
    if root_loaded {
        out.push(Peer { old: Some(!written), ..p });
    }
    if p.asked {
        out.push(Peer { asked: false, old: if m.reaches_all { p.old } else { None }, ..p });
    }
    out.push(Peer { old: None, ..p });
    out
}

/// Whether some order leaves a CPU in the process with the old page after the
/// round returned.
pub fn leaves_a_stale_entry(m: &Machine) -> bool {
    let start = State { step: 0, peers: [Peer { at: At::In, old: None, asked: false }; PEERS] };
    let (mut seen, mut todo) = (HashSet::from([start]), vec![start]);
    while let Some(s) = todo.pop() {
        if s.step == RETURNED && s.peers.iter().any(|p| p.at == At::In && p.old == Some(true)) {
            return true;
        }
        let peers = (0..PEERS).flat_map(|c| {
            peer(s.peers[c], s.step > 0, m).into_iter().map(move |p| {
                let mut t = s;
                t.peers[c] = p;
                t
            })
        });
        todo.extend(peers.chain(originator(&s, m)).filter(|t| seen.insert(*t)));
    }
    false
}
