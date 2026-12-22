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

//! `linux-latency`: the cases, a line each, as the init of a Linux guest or
//! as a program on the host; `linux-latency summarize <label>=<log>...` for
//! the table of a run. As init it powers the guest off at the end, since an
//! init that returns panics the kernel and the panic would end the log.
//! As init it first prints the boot clock, before anything else runs, as
//! the moment the first user process began (src/boot.rs).

use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("summarize") {
        std::process::exit(summarize(&args[1..]));
    }
    let init = kernel_latency_linux::getpid() == 1;
    if init {
        println!("{}", kernel_latency_linux::boot::line(kernel_latency_linux::boot_ms()));
        match kernel_latency_linux::dmesg::read() {
            Ok(log) => {
                kernel_latency_linux::dmesg::lines(&log).iter().for_each(|l| println!("{l}"))
            }
            Err(e) => println!("LINUX dmesg: FAIL syslog {e}"),
        }
    }
    kernel_latency_linux::run();
    if init {
        kernel_latency_linux::guest_oslat::run();
    }
    // Last, so a log that holds it holds every line before it.
    println!("LINUX LATENCY DONE");
    if init {
        let _ = std::io::stdout().flush();
        let r = kernel_latency_linux::power_off();
        println!("LINUX latency: power off refused ({r})");
    }
}

fn summarize(args: &[String]) -> i32 {
    let mut logs = Vec::new();
    for a in args {
        let Some((label, path)) = a.split_once('=') else {
            eprintln!("summarize: {a} is not <label>=<log>");
            return 2;
        };
        match std::fs::read_to_string(path) {
            Ok(text) => logs.push((label.to_string(), text)),
            Err(e) => {
                eprintln!("summarize: {path}: {e}");
                return 1;
            }
        }
    }
    print!("{}", kernel_latency_linux::summary::table(&logs));
    print!("\n{}", kernel_latency_linux::boot::table(&logs));
    0
}
