// NONOS Operating System (AGPL-3.0-or-later)
//! A stick whose configuration runs past one byte of length is bound, and a
//! unit that keeps saying it waits for a START UNIT is sent one each time.

use crate::fixture::bot_config;
use crate::scan::Medium;
use crate::server::serve::Server;
use crate::serving::until_ready;
use crate::sticks::plug;
use crate::xhci::{device, setup, Answer};

const START_UNIT: u8 = 0x1B;
const OK: Answer = Answer::Csw { residue: 0, status: 0 };

fn served(server: &Server) -> u64 {
    let Medium::Ready(d) = server.scanner.medium else { panic!("not ready") };
    d.blocks
}

/// The Bulk-Only stick, its configuration padded with class records to
/// `total` bytes.
fn long_config(total: usize) -> Vec<u8> {
    let mut c = bot_config();
    while c.len() + 60 <= total {
        let mut record = vec![0u8; 60];
        (record[0], record[1]) = (60, 0x24);
        c.extend(record);
    }
    let [lo, hi] = (c.len() as u16).to_le_bytes();
    (c[2], c[3]) = (lo, hi);
    c
}

fn capacity(blocks: u32) -> Answer {
    let mut cap = (blocks - 1).to_be_bytes().to_vec();
    cap.extend_from_slice(&512u32.to_be_bytes());
    Answer::Data(cap)
}

#[test]
fn a_configuration_longer_than_one_byte_of_length_is_bound() {
    plug(crate::fixture::ready_unit(1000));
    let config = long_config(400);
    assert!(config.len() > 255);
    setup(|d| d.config = config);
    let mut server = Server::new();
    until_ready(&mut server, 2_000);
    assert_eq!(served(&server), 1000);
}

#[test]
fn a_unit_waiting_for_its_start_is_sent_one_each_time_it_says_so() {
    let mut waits = vec![0u8; 18];
    (waits[0], waits[2], waits[7], waits[12], waits[13]) = (0x70, 0x02, 10, 0x04, 0x02);
    let mut answers = vec![Answer::Data(vec![0; 36]), OK];
    for _ in 0..3 {
        answers.extend([Answer::Csw { residue: 0, status: 1 }, Answer::Data(waits.clone()), OK]);
        answers.push(OK);
    }
    answers.extend([OK, capacity(1000), OK]);
    plug(answers);
    let mut server = Server::new();
    until_ready(&mut server, 2_000);
    assert_eq!(served(&server), 1000);
    let starts = device(|d| d.commands.iter().filter(|&&op| op == START_UNIT).count());
    assert_eq!(starts, 3, "one START UNIT for each time it said it waits");
}
