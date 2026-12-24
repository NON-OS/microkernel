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

//! Service lookup by name and by port on eight threads while services
//! start, change their name and end (src/services/registry.rs, with the
//! real adopt.rs, unregister.rs and reply_owner.rs over the list of
//! table.rs): three services each claim their reply name, register under
//! one of two names, adopt the reply name and end, again and again, the
//! next run under the other name while the last one's late release runs;
//! four threads look names and ports up; one reads the whole list. A lookup
//! gives only the endpoint under the name or port asked, never one of a
//! process whose end was over before the lookup began; the list never holds
//! two endpoints of one name or port, or one of an ended process; an
//! adopted reply name is not adopted again; and a late release leaves the
//! reply name of the run that now holds it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::adopt::adopt_endpoint;
use super::endpoint::ServiceEndpoint;
use super::error::RegError;
use super::table::{claim, clear, release, teardown, ENDPOINTS, IN_USE};

const SERVICES: u32 = 3;
const RUNS: u64 = 400;
/// `MAX_SERVICES` of registry.rs.
const MAX_SERVICES: usize = 256;
const REGISTRY: &str = include_str!("../../../../src/services/registry.rs");

/// `register_endpoint` of registry.rs past its capability check, which
/// reads the process table: the same entry again is kept, a name or a port
/// another holds is refused, and so is a full list.
pub(super) fn register(name: &str, port: u32, pid: u32) -> Result<(), RegError> {
    let mut eps = ENDPOINTS.lock();
    if eps.iter().any(|e| e.name == name && e.port == port && e.pid == pid) {
        return Ok(());
    }
    if eps.iter().any(|e| e.name == name || e.port == port) {
        return Err(RegError::Exists);
    }
    if eps.len() >= MAX_SERVICES {
        return Err(RegError::Full);
    }
    eps.push(ServiceEndpoint::new(name, port, pid, 0));
    Ok(())
}

/// `lookup_service` and `lookup_port` of registry.rs.
pub(super) fn lookup(name: &str) -> Option<ServiceEndpoint> {
    ENDPOINTS.lock().iter().find(|e| e.name == name).cloned()
}

pub(super) fn lookup_port(port: u32) -> Option<ServiceEndpoint> {
    ENDPOINTS.lock().iter().find(|e| e.port == port).cloned()
}

#[test]
fn register_and_lookup_here_are_those_of_the_registry() {
    let flat: String = REGISTRY.split_whitespace().collect();
    for line in [
        "ifeps.iter().any(|e|e.name==name&&e.port==port&&e.pid==pid){returnOk(());}",
        "ifeps.iter().any(|e|e.name==name||e.port==port){returnErr(RegError::Exists);}",
        "ifeps.len()>=MAX_SERVICES{returnErr(RegError::Full);}",
        "eps.push(ServiceEndpoint::new(name,port,pid,caps));",
        "ENDPOINTS.lock().iter().find(|e|e.name==name).cloned()",
        "ENDPOINTS.lock().iter().find(|e|e.port==port).cloned()",
        "pubconstMAX_SERVICES:usize=256;",
    ] {
        assert!(flat.contains(line), "registry.rs no longer has {line}");
    }
}

/// Service `s`: its two names, its reply name, each with a port of its own.
fn names(s: u32) -> [(String, u32); 3] {
    let base = 6000 + 10 * s;
    [
        (format!("lookup.test.{s}"), base),
        (format!("lookup.test.{s}.renamed"), base + 1),
        (format!("lookup.test.{s}.reply"), base + 2),
    ]
}

fn every_name() -> Vec<(String, u32)> {
    (0..SERVICES).flat_map(names).collect()
}

/// When each process's end was over, counted on one clock every thread
/// reads; and what went wrong.
struct Book {
    ended: HashMap<u32, u64>,
    faults: Vec<String>,
    found: usize,
}

/// Run `n` of service `s`: claim the reply name, register, adopt, end.
fn run(s: u32, n: u64, clock: &AtomicU64, book: &Mutex<Book>) {
    let [primary, renamed, reply] = names(s);
    let (name, port) = if n % 2 == 0 { primary } else { renamed };
    let pid = 100_000 * (s + 1) + n as u32;
    let fault = |m: String| book.lock().unwrap().faults.push(m);
    if let Err(e) = claim(&reply.0, reply.1) {
        fault(format!("run {pid}: the reply name of the last run is left: {e:?}"));
    }
    if let Err(e) = register(&name, port, pid) {
        fault(format!("run {pid}: {name} refused: {e:?}"));
    }
    if let Err(e) = adopt_endpoint(&reply.0, pid, 0) {
        fault(format!("run {pid}: its reply name not adopted: {e:?}"));
    }
    if adopt_endpoint(&reply.0, pid + 1, 0) != Err(RegError::PermissionDenied) {
        fault(format!("run {pid}: its reply name adopted a second time"));
    }
    // The last run's tables freed late, as process/exit/finalize.rs does:
    // its second release finds the name another's and leaves it.
    if n > 0 && release(&reply.0, pid - 1) {
        fault(format!("run {pid}: the last run's late release took its reply name"));
    }
    if lookup(&reply.0).map(|e| e.pid) != Some(pid) {
        fault(format!("run {pid}: its reply name is gone"));
    }
    thread::sleep(Duration::from_micros(50));
    teardown(pid, &reply.0);
    let at = clock.fetch_add(1, Ordering::SeqCst) + 1;
    book.lock().unwrap().ended.insert(pid, at);
}

/// One lookup by name or by port: the endpoint under it, of a process
/// whose end was not over when the lookup began.
fn look(r: u64, clock: &AtomicU64, book: &Mutex<Book>) {
    let all = every_name();
    let (name, port) = &all[r as usize % all.len()];
    let began = clock.load(Ordering::SeqCst);
    let got = if r % 3 == 0 { lookup_port(*port) } else { lookup(name) };
    let Some(e) = got else { return };
    let mut b = book.lock().unwrap();
    b.found += 1;
    if (&e.name, e.port) != (name, *port) {
        b.faults.push(format!("asked {name} at {port}, got {} at {}", e.name, e.port));
    }
    if let Some(&end) = b.ended.get(&e.pid) {
        if end <= began {
            b.faults.push(format!("{name} gave pid {}, whose end was over at {end}", e.pid));
        }
    }
}

/// The whole list: one endpoint a name and a port, none of an ended run.
/// The book first: a run is marked ended only once its endpoints are gone,
/// so the list read under it holds none of a run marked ended.
fn audit(book: &Mutex<Book>) {
    let mut b = book.lock().unwrap();
    let eps = ENDPOINTS.lock().clone();
    for (i, e) in eps.iter().enumerate() {
        if eps[..i].iter().any(|o| o.name == e.name || o.port == e.port) {
            b.faults.push(format!("two endpoints share {} or {}", e.name, e.port));
        }
        if e.pid != 0 && b.ended.contains_key(&e.pid) {
            b.faults.push(format!("{} kept by pid {}, which has ended", e.name, e.pid));
        }
    }
}

#[test]
fn lookups_while_services_start_rename_and_end_find_only_live_endpoints() {
    let _one = IN_USE.lock().unwrap_or_else(|e| e.into_inner());
    clear();
    let clock = Arc::new(AtomicU64::new(0));
    let book = Arc::new(Mutex::new(Book { ended: HashMap::new(), faults: Vec::new(), found: 0 }));
    let stop = Arc::new(AtomicBool::new(false));
    let mut services = Vec::new();
    for s in 0..SERVICES {
        let (c, b) = (Arc::clone(&clock), Arc::clone(&book));
        services.push(thread::spawn(move || (0..RUNS).for_each(|n| run(s, n, &c, &b))));
    }
    let mut readers = Vec::new();
    for l in 0..4u64 {
        let (c, b, st) = (Arc::clone(&clock), Arc::clone(&book), Arc::clone(&stop));
        readers.push(thread::spawn(move || {
            let mut r = 0x9E37_79B9u64.wrapping_mul(l + 1);
            while !st.load(Ordering::Relaxed) {
                r ^= r << 13;
                r ^= r >> 7;
                r ^= r << 17;
                look(r, &c, &b);
            }
        }));
    }
    {
        let (b, st) = (Arc::clone(&book), Arc::clone(&stop));
        readers.push(thread::spawn(move || {
            while !st.load(Ordering::Relaxed) {
                audit(&b);
                thread::sleep(Duration::from_micros(100));
            }
        }));
    }
    assert_eq!(services.len() + readers.len(), 8);
    for t in services {
        t.join().unwrap();
    }
    stop.store(true, Ordering::Relaxed);
    for t in readers {
        t.join().unwrap();
    }
    audit(&book);
    let b = book.lock().unwrap();
    let left = ENDPOINTS.lock().len();
    clear();
    assert!(b.faults.is_empty(), "{:?}", &b.faults[..b.faults.len().min(5)]);
    assert_eq!(left, 0, "{left} endpoints left once every run ended");
    assert_eq!(b.ended.len(), (SERVICES as u64 * RUNS) as usize);
    assert!(b.found >= 1_000, "lookups found a live endpoint only {} times", b.found);
}
