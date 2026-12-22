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

//! The findings the security monitor raises (capsule_process_manager
//! pm/security/monitor.rs), over rows as the
//! kernel table gives them: a watched service seen and then gone, a process
//! pinned at full cpu for SUSTAIN_SAMPLES refreshes in a row, and a holder
//! of admin authority that is not init; worst first.

use nonos_libc::PROC_NAME_LEN;

use processes_screen_proofs::pm::security::sensitive::ADMIN;
use processes_screen_proofs::pm::security::{Level, Monitor};
use processes_screen_proofs::pm::Row;

fn row(pid: u32, name: &[u8], cpu_pct: u8, caps: u64) -> Row {
    let mut n = [0u8; PROC_NAME_LEN];
    n[..name.len()].copy_from_slice(name);
    Row {
        pid,
        ppid: 1,
        name: n,
        name_len: name.len() as u8,
        state: 2,
        priority: 0,
        caps,
        mem_kb: 0,
        mapped_kb: 0,
        vma_count: 0,
        cpu_pct,
        user_pct: 0,
        uptime_ms: 0,
        syscalls: 0,
        ipc_tx: 0,
        ipc_rx: 0,
        faults: 0,
        switches: 0,
        sysc_ps: 0,
        ipc_ps: 0,
        fault_ps: 0,
    }
}

fn found(m: &mut Monitor, rows: &[Row]) -> Vec<(&'static [u8], u32, Vec<u8>)> {
    m.evaluate(rows).iter().map(|a| (a.level.label(), a.pid, a.name().to_vec())).collect()
}

#[test]
fn a_watched_service_seen_and_then_gone_is_critical() {
    let mut m = Monitor::new();
    let up = [row(3, b"keyring", 0, 0), row(9, b"app.files", 0, 0)];
    assert!(found(&mut m, &up).is_empty(), "both running");
    assert_eq!(found(&mut m, &up[1..]), [(Level::Critical.label(), 0, b"keyring".to_vec())]);
    assert_eq!(found(&mut m, &up[1..]).len(), 1, "still gone, still said");
    assert!(found(&mut m, &up).is_empty(), "back again");
    let mut fresh = Monitor::new();
    assert!(found(&mut fresh, &up[1..]).is_empty(), "never seen is not missing");
}

#[test]
fn full_cpu_is_a_finding_only_from_the_third_sample_in_a_row() {
    let mut m = Monitor::new();
    let hot = [row(9, b"app.files", 95, 0)];
    assert!(found(&mut m, &hot).is_empty());
    assert!(found(&mut m, &hot).is_empty(), "two samples");
    assert_eq!(found(&mut m, &hot), [(Level::Warn.label(), 9, b"app.files".to_vec())]);
    assert!(found(&mut m, &[row(9, b"app.files", 94, 0)]).is_empty(), "a dip");
    assert!(found(&mut m, &hot).is_empty(), "and the count starts again");
    let mut warm = Monitor::new();
    for _ in 0..5 {
        assert!(found(&mut warm, &[row(9, b"app.files", 94, 0)]).is_empty(), "94 is not pinned");
    }
}

#[test]
fn admin_held_by_any_but_init_is_said_and_the_worst_comes_first() {
    let mut m = Monitor::new();
    let rows = [row(1, b"init", 0, ADMIN), row(7, b"app.x", 0, ADMIN), row(3, b"keyring", 0, 0)];
    assert_eq!(found(&mut m, &rows), [(Level::Info.label(), 7, b"app.x".to_vec())]);
    let gone = [row(1, b"init", 0, ADMIN), row(7, b"app.x", 0, ADMIN)];
    let order: Vec<&[u8]> = found(&mut m, &gone).iter().map(|f| f.0).collect();
    assert_eq!(order, [Level::Critical.label(), Level::Info.label()], "worst first");
}
