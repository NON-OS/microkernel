// NONOS Operating System (AGPL-3.0-or-later)
//! Work that comes while a core is on its way to its halt, and many processes
//! queued from many cores at once. No timer ends a wait here.

use crate::arch::aarch64::user_cpu::publish;
use crate::loop_tests::{alike, all_idle, until};
use crate::machine::{run_as, start};
use crate::process::{after_empty, queue, ran};

#[test]
fn work_queued_between_the_look_and_the_halt_is_taken() {
    for cpu in 1..10 {
        // No other core may take it.
        let mut held = alike();
        (1..10).filter(|&other| other != cpu).for_each(|other| held[other].open = 1);
        let _turn = start(held);
        after_empty(cpu, || {
            run_as(0);
            queue(7);
        });
        publish();
        until("the process queued as the core went to halt", || ran().contains_key(&7));
    }
}

#[test]
fn each_of_many_processes_runs_once_on_some_core() {
    let _turn = start(alike());
    publish();
    all_idle(&[]);
    let producers = (0..4u32).map(|of| {
        std::thread::spawn(move || {
            run_as(0);
            for pid in 0..5000 {
                queue(of * 5000 + pid + 1);
                // Now and then the cores run dry and halt.
                if pid % 64 == of {
                    std::thread::sleep(std::time::Duration::from_micros(200));
                }
            }
        })
    });
    producers.collect::<Vec<_>>().into_iter().for_each(|p| p.join().unwrap());
    until("every process", || ran().len() == 20_000);
}
