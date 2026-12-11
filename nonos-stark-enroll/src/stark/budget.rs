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

//! How many proofs run at once: NONOS_JOBS, else every core but one, and
//! never more than the memory budget holds at one proof peak each.

/*
 * One format 8 attestation proof peaks well under this (the engine
 * measured peak is printed per proof); the margin covers the allocator
 * and the trace of the longest slot. A format 7 proof peaked near 3 GB,
 * which is what held an 8 GiB machine to two proofs at once.
 */
const PER_PROOF: u64 = 512 << 20;

/// Workers for `jobs` proofs. NONOS_JOBS, or NONOS_ENROLL_JOBS as before,
/// wins when set; otherwise cores - 1, at least 1. Either way capped by
/// NONOS_PROOF_MEM_MB (default three quarters of the memory of the machine)
/// divided by PER_PROOF, and by the number of jobs.
pub fn workers(jobs: usize) -> usize {
    let asked = ["NONOS_JOBS", "NONOS_ENROLL_JOBS"]
        .iter()
        .find_map(|v| std::env::var(v).ok().and_then(|s| s.parse::<usize>().ok()));
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    width(asked, cores, memory_budget(), jobs)
}

fn width(asked: Option<usize>, cores: usize, budget: u64, jobs: usize) -> usize {
    let want = asked.unwrap_or(cores.saturating_sub(1)).max(1);
    let by_memory = (budget / PER_PROOF).max(1) as usize;
    want.min(by_memory).min(jobs.max(1))
}

#[test]
fn eight_cores_and_eight_gib_prove_seven_at_once() {
    let gib = 1u64 << 30;
    assert_eq!(width(None, 8, 6 * gib, 170), 7, "cores - 1 within the memory");
    assert_eq!(width(None, 1, 6 * gib, 170), 1, "one core still proves");
    assert_eq!(width(Some(0), 8, 6 * gib, 170), 1, "NONOS_JOBS=0 is one");
    assert_eq!(width(Some(16), 8, gib, 170), 2, "memory caps what was asked");
    assert_eq!(width(None, 8, 6 * gib, 3), 3, "no more workers than proofs");
}

/// Bytes the proofs may use together.
pub fn memory_budget() -> u64 {
    let set = std::env::var("NONOS_PROOF_MEM_MB").ok().and_then(|s| s.parse::<u64>().ok());
    match set {
        Some(mb) => mb << 20,
        None => memory_bytes().map_or(4 << 30, |m| m / 4 * 3),
    }
}

/// The memory of the machine: /proc/meminfo on Linux, hw.memsize on macOS.
fn memory_bytes() -> Option<u64> {
    if let Ok(info) = std::fs::read_to_string("/proc/meminfo") {
        let kb = info.lines().find(|l| l.starts_with("MemTotal:"))?.split_whitespace().nth(1)?;
        return kb.parse::<u64>().ok().map(|k| k * 1024);
    }
    let out = std::process::Command::new("sysctl").args(["-n", "hw.memsize"]).output().ok()?;
    String::from_utf8(out.stdout).ok()?.trim().parse().ok()
}

/// The peak resident of this process set in KiB (VmHWM), where the kernel says.
pub fn peak_rss_kb() -> Option<u64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    s.lines().find(|l| l.starts_with("VmHWM:"))?.split_whitespace().nth(1)?.parse().ok()
}
