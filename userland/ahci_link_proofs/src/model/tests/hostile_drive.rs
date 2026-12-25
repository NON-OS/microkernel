// NONOS Operating System (AGPL-3.0-or-later)
//! A drive and port that misbehave in every way the model knows, drawn at
//! random and at once: a drive busy for any time, a link slow to return or
//! gone, an engine that will not stop, errors the HBA posts on send, a
//! byte count that lies, slots it never issued, a drive that resets itself,
//! commands that end in error, short or never. Each port takes several
//! requests in a row, so what one leaves behind meets the next. Every
//! request answers before the kernel stops waiting, with a status a client
//! can read; a wedged port answers at once and issues nothing; and on an
//! HBA whose byte count is the bytes it moved, a read that answers Ok
//! holds its own sectors.

use std::time::Duration;

use super::failure::status;
use crate::clock::now;
use crate::constants::ata::SECTOR_SIZE;
use crate::constants::budget::KERNEL_REPLY_MS;
use crate::engine::transfer::transfer;
use crate::model::state::LINK_UP;
use crate::model::{pattern, CrStuck, Outcome, Rig, Step};
use crate::protocol::{ata_status, E_IO, E_NODEV, E_TIMEDOUT};

const KERNEL_WAIT: Duration = Duration::from_millis(KERNEL_REPLY_MS);
const REQUESTS: usize = 6;
/// Reads stay below this sector and writes at or above it, so a read
/// answers the medium as it was made.
const WRITES_FROM: u64 = 1 << 16;

struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[(self.next() % from.len() as u64) as usize]
    }

    fn one_in(&mut self, n: u64) -> bool {
        self.next().is_multiple_of(n)
    }
}

fn step(d: &mut Draw) -> Step {
    let ms = d.pick(&[1, 1, 40, 2_500, 29_000, 31_000, 1_000_000]);
    let outcome = match d.next() % 4 {
        0 => Outcome::Error(d.next() as u8),
        1 => Outcome::Short(d.pick(&[1, 511, 512, 4_096])),
        _ => Outcome::Clean,
    };
    Step { ms, outcome }
}

/// A port drawn from `seed`, its drive running a script of hostile steps.
fn hostile_port(d: &mut Draw) -> Rig {
    let script = (0..REQUESTS * 3).map(|_| step(d)).collect();
    let rig = Rig::new(script, d.one_in(2));
    let mut hba = rig.hba();
    let q = &mut hba.quirks;
    q.bsy_on_send = d.one_in(2);
    q.cr_stuck = d.pick(&[CrStuck::No, CrStuck::No, CrStuck::UntilReset, CrStuck::Always]);
    q.link_ms = d.pick(&[10, 500, 1_990, 2_500]);
    if d.one_in(3) {
        q.busy_until = Some(now() + Duration::from_millis(d.pick(&[500, 2_500, 30_500, 100_000])));
    }
    if d.one_in(3) {
        q.reset_ms = Some(d.pick(&[10, 990, 5_000, 40_000]));
    }
    if d.one_in(4) {
        q.prdbc = Some(d.pick(&[0, 511, 512, 4_096, u32::MAX]));
    }
    if d.one_in(4) {
        q.fatal_on_send = Some(d.pick(&[1 << 27, 1 << 28, 1 << 29, 1 << 24, 1 << 22, 1 << 6]));
    }
    if d.one_in(5) {
        q.self_reset_ms = Some(d.pick(&[5, 500, 20_000]));
    }
    if d.one_in(8) {
        q.sticky = (d.pick(&[0, 1 << 3, 1 << 31]), d.pick(&[0, 1, 1 << 7]));
    }
    if d.one_in(8) {
        q.stuck_det = Some(d.pick(&[0, 1, 4]));
    }
    if d.one_in(6) {
        hba.reg.ssts = d.pick(&[0, 0x121, 0x104, 0x7]);
    } else {
        hba.reg.ssts = LINK_UP;
    }
    drop(hba);
    rig
}

/// A status a client can read: a plain errno, or the disk's own status and
/// error registers in the range above the errnos (`ata_status`).
fn readable(status: i32) -> bool {
    matches!(status, E_IO | E_NODEV | E_TIMEDOUT) || (-status) & !0xffff == -ata_status(0)
}

#[test]
fn a_hostile_drive_never_holds_a_request_past_the_kernels_wait() {
    // Answered Ok, failed, given up on, refused as wedged.
    let mut seen = [0u32; 4];
    for seed in 1..=600u64 {
        let mut d = Draw(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let mut rig = hostile_port(&mut d);
        let (regs, counted) = (rig.regs(), rig.hba().quirks.prdbc.is_none());
        for n in 0..REQUESTS {
            let write = d.one_in(3);
            let sectors = d.pick(&[1u32, 8, 64]);
            let lba = d.next() % 4_096 + if write { WRITES_FROM } else { 0 };
            let (wedged, issued, t) = (rig.port.wedged, rig.hba().count.issued, now());
            let r = transfer(&mut rig.port, regs, lba, sectors, write);
            let took = now() - t;
            let at = format!("seed {seed}, request {n}");
            assert!(took < KERNEL_WAIT, "{at}: answered {r:?} after {took:?}");
            if wedged {
                assert_eq!(r, Err(crate::error::AhciError::Wedged), "{at}");
                assert_eq!(rig.hba().count.issued, issued, "{at}: issued on a wedged port");
            }
            match r {
                Ok(()) => {
                    if counted && !write {
                        let want: Vec<u8> = (lba..lba + sectors as u64).flat_map(pattern).collect();
                        let got = rig.data(sectors as usize * SECTOR_SIZE);
                        assert!(got == want, "{at}: a read answered Ok with other data");
                    }
                    seen[0] += 1;
                }
                Err(e) => {
                    let s = status(&rig.port, e);
                    assert!(readable(s), "{at}: {e:?} answered {s}");
                    seen[match s {
                        E_TIMEDOUT => 2,
                        E_NODEV => 3,
                        _ => 1,
                    }] += 1;
                }
            }
        }
    }
    assert!(seen.iter().all(|&n| n > 50), "outcomes reached: {seen:?}");
}
