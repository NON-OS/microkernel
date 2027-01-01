// NONOS Operating System (AGPL-3.0-or-later)
//! The start of a coprocessor from its CPU on, found halted or running,
//! over a mailbox that says anything and a domain whose maps and unmaps may
//! fail: it never panics and always ends. One started here is sent nothing
//! before its first word, no run is unmapped while it runs, and a failure
//! leaves it halted; one found running is never written to. Exactly the
//! runs said to be kept stay mapped, and none is freed while mapped.

#![no_main]

use apple_proofs::apple::asc_cpu::*;
use apple_proofs::apple::coproc_memory::CoprocMemory;
use apple_proofs::apple::mtp_bring_up::*;
use apple_proofs::apple::mtp_hold::{CpuAndMemory, Hold};
use libfuzzer_sys::fuzz_target;

#[path = "../models/halted.rs"]
mod halted;
use halted::{Asc, Frames, Space};

fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_at_checked(3) else { return };
    let control = u32::from(head[2]);
    let found_running = control & CPU_RUN != 0;
    let asc = Asc::new(rest, control);
    let space = Space::new(&asc, head[0]);
    let memory = CoprocMemory::new(space, Frames::default(), (0, 0x100_0000)).unwrap();
    let cpu = Cpu::start(&asc).unwrap();
    assert!(cpu.started_here() != found_running && asc.running());
    let (mut now, pace) = (0u64, 1 + (u64::from(head[1]) << 20));
    let mut waking = match cpu.started_here() {
        true => BringUp::listen(&asc, now),
        false => BringUp::wake(&asc, now),
    };
    let mut held = CpuAndMemory { cpu, memory };
    let mut steps = 0u64;
    let kept = loop {
        steps += 1;
        assert!(steps <= BRING_UP_NS / pace + 2 + u64::from(BRING_UP_MESSAGES), "it does not end");
        now = now.saturating_add(pace);
        // The last bytes of the script are zeroes, on which it falls silent.
        if asc.script.borrow().is_empty() {
            now = now.max(BRING_UP_NS);
        }
        match waking.step(&mut held, now) {
            Ok(Came::Waking(w)) => waking = w,
            Ok(Came::Up(_)) => break held.release(),
            Err(f) => break f.kept,
        }
    };
    assert_eq!(asc.running(), found_running, "left as it was found");
    let m = &held.memory;
    assert_eq!((m.space.maps.len(), m.runs().count()), (kept, kept), "not the runs kept");
    assert!(m.space.maps.values().all(|pa| m.frames.1.contains_key(pa)), "freed while mapped");
});
