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

//! An EC that sticks at any point of any transaction: busy for ever after
//! some byte, or taking bytes and never answering, slow by any amount, with
//! bytes left over or an output buffer that never empties. Every read,
//! write and query ends within `TRANSACTION_MS` of sleeping, all its waits
//! together, a drain within that for each query it makes, and each touches
//! only the EC's two ports; and an EC that sticks
//! for good is read at most `STRIKES + TRIALS` more times in the boot. A
//! write the EC drops cannot be told from one it took: the handshake gives
//! no answer to wait for, so only a read or query can find it stuck.

use crate::ec::{
    drain, query, read, write, EcError, Health, MAX_QUERIES, STRIKES, TRANSACTION_MS, TRIALS,
};
use crate::ec_model::{EcModel, PORTS};
use crate::events::{EventIo, Storms};

/// Looks at the status a wait makes back to back before it sleeps.
const SPINS: u64 = 64;
/// What one transaction may sleep, all its waits together.
const WAIT_MS: u64 = TRANSACTION_MS as u64;
/// Status reads a flush may make before each command.
const FLUSH: u64 = 16;

/// A seeded xorshift: the same cases each run.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n.max(1)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum How {
    Fine,
    /// The input buffer busy for ever after `after` bytes.
    Busy,
    /// Bytes after `after` taken and dropped: the EC never answers them.
    Deaf,
}

struct Sticky {
    ec: EcModel,
    how: How,
    after: u32,
    writes: u32,
    reads: u64,
    elsewhere: u32,
}

impl Sticky {
    fn new(how: How, after: u32, delay: u32) -> Self {
        Sticky { ec: EcModel::new(delay), how, after, writes: 0, reads: 0, elsewhere: 0 }
    }
}

impl EventIo for Sticky {
    fn read(&mut self, port: u16, width: u8) -> Option<u16> {
        self.reads += 1;
        if port != PORTS.data && port != PORTS.command {
            self.elsewhere += 1;
        }
        self.ec.read(port, width)
    }

    fn write(&mut self, port: u16, width: u8, v: u16) -> bool {
        if port != PORTS.data && port != PORTS.command {
            self.elsewhere += 1;
        }
        self.writes += 1;
        if self.writes > self.after {
            match self.how {
                How::Fine => {}
                How::Busy => self.ec.stuck = true,
                How::Deaf => return true,
            }
        }
        self.ec.write(port, width, v)
    }

    fn sleep(&mut self, ms: u64) {
        self.ec.sleep(ms);
    }

    fn now_ms(&mut self) -> u64 {
        self.ec.now_ms()
    }
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Read(u8),
    Write(u8, u8),
    Query,
    Drain,
}

impl Op {
    /// The transactions it may make, the waits in each, and the status
    /// looks besides (a drain's for SCI_EVT).
    fn waits(self) -> (u64, u64, u64) {
        let q = MAX_QUERIES as u64;
        match self {
            Op::Read(_) => (1, 3, 0),
            Op::Write(..) => (1, 4, 0),
            Op::Query => (1, 2, 0),
            Op::Drain => (q, 2, q + 1),
        }
    }

    fn run(self, io: &mut Sticky, storms: &mut Storms) -> Result<(), EcError> {
        match self {
            Op::Read(a) => read(&PORTS, io, a).map(drop),
            Op::Write(a, v) => write(&PORTS, io, a, v),
            Op::Query => query(&PORTS, io).map(drop),
            Op::Drain => drain(&PORTS, io, storms).map(drop),
        }
    }
}

fn any_op(r: &mut Rng) -> Op {
    match r.below(4) {
        0 => Op::Read(r.below(256) as u8),
        1 => Op::Write(r.below(256) as u8, r.below(256) as u8),
        2 => Op::Query,
        _ => Op::Drain,
    }
}

fn any_ec(r: &mut Rng) -> Sticky {
    let how = [How::Fine, How::Busy, How::Deaf][r.below(3) as usize];
    let delay = match r.below(4) {
        0 => 0,
        1 => r.below(64) as u32,
        2 => r.below(SPINS + WAIT_MS + 200) as u32,
        _ => r.below(3) as u32,
    };
    let mut io = Sticky::new(how, r.below(5) as u32, delay);
    for _ in 0..r.below(3) {
        io.ec.tricks.stale.push_back(r.below(256) as u8);
    }
    io.ec.tricks.obf_stuck = r.below(10) == 0;
    io.ec.tricks.endless = r.below(10) == 0;
    for _ in 0..r.below(4) {
        io.ec.events.push_back(1 + r.below(255) as u8);
    }
    io
}

#[test]
fn every_transaction_ends_within_its_waits_however_the_ec_sticks() {
    let mut timeouts = 0;
    for seed in 0..4000 {
        let mut r = Rng::new(seed);
        let (mut io, op) = (any_ec(&mut r), any_op(&mut r));
        let (txs, waits, looks) = op.waits();
        let got = op.run(&mut io, &mut Storms::default());
        let why =
            format!("seed {seed} {op:?} {:?} after {} delay {}", io.how, io.after, io.ec.delay);
        assert!(io.ec.slept_ms <= txs * WAIT_MS, "{why}: slept {}", io.ec.slept_ms);
        let per_tx = waits * (SPINS + 1) + WAIT_MS + (FLUSH * 2 + 1) + waits;
        assert!(io.reads <= txs * per_tx + looks, "{why}: {} reads", io.reads);
        assert_eq!(io.elsewhere, 0, "{why}: only the EC's two ports");
        if io.ec.tricks.obf_stuck {
            // A drain with no event pending ends on its first status read.
            let drained = matches!(op, Op::Drain) && got.is_ok();
            assert!(drained || got == Err(EcError::Timeout), "{why}: a buffer that never empties");
            assert!(io.reads <= 2 * FLUSH + 1, "{why}: {} reads, the flush's bound", io.reads);
        }
        if got == Err(EcError::Timeout) {
            timeouts += 1;
        }
    }
    assert!(timeouts > 400, "the sweep reaches the timeouts: {timeouts}");
}

#[test]
fn an_ec_that_sticks_on_any_byte_times_out_after_half_a_second() {
    for (op, bytes) in [(Op::Read(0x40), 2), (Op::Write(0x41, 7), 3), (Op::Query, 1)] {
        for after in 0..bytes {
            for how in [How::Busy, How::Deaf] {
                let mut io = Sticky::new(how, after, 0);
                let got = op.run(&mut io, &mut Storms::default());
                let why = format!("{op:?} {how:?} after {after}");
                if how == How::Deaf && matches!(op, Op::Write(..)) {
                    assert_eq!(got, Ok(()), "{why}: a dropped byte has no answer to miss");
                    assert_eq!(io.ec.slept_ms, 0, "{why}");
                    continue;
                }
                assert_eq!(got, Err(EcError::Timeout), "{why}");
                assert_eq!(io.ec.slept_ms, WAIT_MS, "{why}: the transaction's wait, then given up");
            }
        }
    }
}

/// One transaction's sleeping is shared by its waits: a read whose EC is
/// slow on both bytes it waits for runs out at half of `TRANSACTION_MS` a
/// byte, past the looks back to back, not at the whole of it a byte.
#[test]
fn a_slow_ec_answers_inside_the_transaction_and_one_past_it_times_out() {
    let ok = |delay| {
        let mut io = Sticky::new(How::Fine, 0, delay);
        io.ec.mem[0x40] = 0x5A;
        let got = read(&PORTS, &mut io, 0x40);
        assert!(io.ec.slept_ms <= WAIT_MS, "delay {delay}: slept {}", io.ec.slept_ms);
        assert!(got.is_ok() || io.ec.slept_ms == WAIT_MS, "delay {delay}: {got:?}");
        got == Ok(0x5A)
    };
    let first = (0..2000).find(|&d| !ok(d)).expect("a delay past the transaction");
    assert!((first..2000).step_by(7).all(|d| !ok(d)), "past it, every delay times out");
    assert!((0..first).all(ok), "below it, every delay answers");
    let shared = SPINS + WAIT_MS / 2;
    assert!(u64::from(first).abs_diff(shared) <= 2, "{first} looks a byte, about {shared}");
    for delay in [0, 1, 63, 64, 200] {
        let mut io = Sticky::new(How::Fine, 0, delay);
        assert_eq!(write(&PORTS, &mut io, 0x41, 0xC3), Ok(()), "delay {delay}");
        assert_eq!(io.ec.mem[0x41], 0xC3, "delay {delay}");
    }
}

#[test]
fn an_ec_stuck_for_good_is_asked_a_bounded_number_of_times_in_the_boot() {
    for seed in 0..300 {
        let mut r = Rng::new(seed);
        let mut io = Sticky::new([How::Busy, How::Deaf][r.below(2) as usize], u32::MAX, 0);
        let (mut h, mut storms, mut asked) = (Health::default(), Storms::default(), 0u32);
        let stick_at = r.below(50);
        for step in 0..2000u64 {
            if step == stick_at {
                io.after = io.writes;
            }
            io.ec.tricks.now = io.ec.slept_ms + step * 50;
            if !h.usable() && !h.retry(io.ec.tricks.now) {
                continue;
            }
            let op = if r.below(2) == 0 { Op::Read(r.below(256) as u8) } else { Op::Query };
            if step >= stick_at {
                asked += 1;
            }
            h.note(&op.run(&mut io, &mut storms));
        }
        assert!(!h.usable(), "seed {seed}: off at the end");
        let most = u32::from(STRIKES) + u32::from(TRIALS);
        assert!(asked <= most, "seed {seed}: asked {asked} times after it stuck, at most {most}");
    }
}
