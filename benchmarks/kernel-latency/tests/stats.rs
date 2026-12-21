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

//! The statistic, the line and the summary parser, held to the NONOS forms
//! they mirror.

use kernel_latency_linux::stats::{line, spread};
use kernel_latency_linux::summary::{parse, table, Parsed};

#[test]
fn spread_takes_the_nonos_ranks() {
    assert_eq!(spread(&mut []), (0, 0));
    assert_eq!(spread(&mut [7]), (7, 7));
    let mut ten: Vec<u64> = (1..=10).rev().collect();
    assert_eq!(spread(&mut ten), (6, 10));
    let mut many: Vec<u64> = (0..2000).collect();
    assert_eq!(spread(&mut many), (1000, 1800));
}

#[test]
fn line_has_the_nonos_shape() {
    let ok = line("futex call and reply", Ok((900, 1200)), "tsc");
    assert_eq!(ok, "LINUX latency futex call and reply: p50=900 p90=1200 n=2000 clock=tsc");
    let fail = line("pipe call and reply", Err("pipe: no".into()), "tsc");
    assert_eq!(fail, "LINUX latency pipe call and reply: FAIL pipe: no");
}

#[test]
fn parse_reads_both_systems_alike() {
    let nonos = "NONOS latency ipc call and reply: p50=1500 p90=1800 n=2000 clock=tsc\r";
    match parse(nonos) {
        Some(Parsed::Figure { system, what, p50, p90, clock }) => {
            assert_eq!((system.as_str(), what.as_str()), ("NONOS", "ipc call and reply"));
            assert_eq!((p50, p90, clock.as_str()), (1500, 1800, "tsc"));
        }
        _ => panic!("a NONOS line did not parse"),
    }
    assert!(matches!(parse("LINUX latency x: FAIL y"), Some(Parsed::Fail { .. })));
    assert!(parse("NONOS LATENCY DONE").is_none());
    assert!(parse("LINUX latency x: p50=1 p90=two n=3 clock=tsc").is_none());
    assert!(parse("LINUX latency x: p90=1 p50=2 n=3 clock=tsc").is_none());
}

#[test]
fn table_takes_the_median_boot_and_counts_a_lost_case() {
    let boot = |p50: u64, gate: bool| {
        let mut t = format!(
            "LINUX latency futex call and reply: p50={p50} p90={} n=2000 clock=tsc\n",
            p50 + 10
        );
        if gate {
            t += "LINUX latency syscall gate (getpid): p50=80 p90=90 n=2000 clock=tsc\n";
        }
        ("linux-kvm".to_string(), t)
    };
    let t = table(&[boot(300, true), boot(100, true), boot(200, false)]);
    assert!(
        t.contains(
            "| linux-kvm | futex call and reply | 3 | 200 (100-300) | 210 (110-310) | 0 | tsc |"
        ),
        "{t}"
    );
    assert!(
        t.contains("| linux-kvm | syscall gate (getpid) | 3 | 80 (80-80) | 90 (90-90) | 1 | tsc |"),
        "{t}"
    );
}

#[test]
fn boot_reads_both_systems_and_skips_the_host() {
    use kernel_latency_linux::boot::{first_user_ms, line, table};
    assert_eq!(line(412), "LINUX boot first_user_ms=412");
    assert!(line(-22).contains("FAIL"));
    assert_eq!(first_user_ms("noise\nLINUX boot first_user_ms=412\r\n"), Some(412));
    let nonos = "[BENCH] 1000 kernel_entry\r\n[BENCH] 1800 vm_ready\r\n[BENCH] 2250 init_enter_userspace\r\n";
    assert_eq!(first_user_ms(nonos), Some(1250));
    assert_eq!(first_user_ms("[BENCH] 2250 init_enter_userspace\n"), None);
    assert_eq!(first_user_ms("[BENCH] 900 kernel_entry\n[BENCH] 800 init_enter_userspace\n"), None);
    let logs = [
        ("NONOS, KVM guest".to_string(), nonos.to_string()),
        ("NONOS, KVM guest".to_string(), String::new()),
        ("Linux, host".to_string(), "LINUX latency x: p50=1 p90=2 n=3 clock=tsc\n".to_string()),
    ];
    let t = table(&logs);
    assert!(t.contains("| NONOS, KVM guest | 2 | 1250 (1250-1250) | 1 |"), "{t}");
    assert!(!t.contains("Linux, host"), "{t}");
    assert_eq!(table(&logs[2..]), "", "a host run alone has no boot table");
}
