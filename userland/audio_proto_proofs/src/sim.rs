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

//! The machine the server plays on, for the host: a clock in milliseconds
//! and the PCM drivers it calls, each with the queue its own driver keeps
//! and drained by its device at 48 kHz, as driver.hda0 and
//! driver.usb_audio0 speak the sink wire. A USB device can be pulled: its
//! driver then answers E_NODEV and says it has no device, or answers
//! nothing at all, as one wedged on the pull would; a call it leaves
//! unanswered costs the server the call's timeout.

use std::cell::RefCell;
use std::collections::VecDeque;

/// The ports the sim serves its drivers on.
pub const HDA: u32 = 0x101;
pub const USB: u32 = 0x102;
/// driver.hda0's queue (capsule_driver_hda/src/audio/queue.rs).
pub const HDA_QUEUE_BYTES: usize = 0x1_0000;
/// driver.usb_audio0's (capsule_driver_usb_audio/src/serve/queue.rs).
pub const USB_QUEUE_BYTES: usize = 32 * 1024;
/// 48 kHz stereo: the samples a device plays each millisecond.
pub const SAMPLES_PER_MS: usize = 96;
/// How long the server waits on a driver that does not answer
/// (capsule_audio/src/sink/call.rs).
pub const CALL_TIMEOUT_MS: u64 = 1_000;

const HDR_LEN: usize = 20;
const OP_WRITE_PCM: u16 = 7;
const OP_STREAM_START: u16 = 8;
const OP_STREAM_STOP: u16 = 9;
const OP_OUTPUT_STATUS: u16 = 10;
const E_OK: i32 = 0;
const E_AGAIN: i32 = -11;
const E_INVAL: i32 = -22;
const E_NODEV: i32 = -19;
const READY: u32 = 0;
const NO_DEVICE: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plug {
    In,
    /// Pulled, and the driver has noticed: it answers that it has none.
    Out,
    /// Pulled, and the driver answers nothing.
    Wedged,
}

pub struct Driver {
    cap_samples: usize,
    queue: VecDeque<i16>,
    pub plug: Plug,
    pub running: bool,
    /// The queue has held something since the stream started, so an empty
    /// one now is a gap the listener hears.
    fed: bool,
    /// Milliseconds the device had less than a millisecond to play while
    /// running and fed.
    pub underruns: u64,
    pub played_ms: u64,
    /// Milliseconds played that were all silence.
    pub silent_ms: u64,
    /// What was played, when the test asks to keep it.
    pub keep: bool,
    pub played: Vec<i16>,
}

impl Driver {
    fn new(queue_bytes: usize) -> Self {
        Self {
            cap_samples: queue_bytes / 2,
            queue: VecDeque::new(),
            plug: Plug::In,
            running: false,
            fed: false,
            underruns: 0,
            played_ms: 0,
            silent_ms: 0,
            keep: false,
            played: Vec::new(),
        }
    }

    fn tick(&mut self) {
        if self.plug != Plug::In || !self.running {
            return;
        }
        if self.queue.len() < SAMPLES_PER_MS {
            if self.fed {
                self.underruns += 1;
            }
            self.queue.clear();
            return;
        }
        let ms: Vec<i16> = self.queue.drain(..SAMPLES_PER_MS).collect();
        if ms.iter().all(|&s| s == 0) {
            self.silent_ms += 1;
        }
        if self.keep {
            self.played.extend(ms);
        }
        self.played_ms += 1;
    }

    /// The reply to one request, or none from a wedged driver.
    fn answer(&mut self, tx: &[u8], rx: &mut [u8]) -> usize {
        if self.plug == Plug::Wedged || tx.len() < HDR_LEN {
            return 0;
        }
        let op = u16::from_le_bytes([tx[6], tx[7]]);
        let gone = self.plug == Plug::Out;
        let (status, verdict) = match op {
            OP_WRITE_PCM if gone => (E_NODEV, None),
            OP_WRITE_PCM => (self.take(&tx[HDR_LEN..]), None),
            OP_STREAM_START if gone => (E_NODEV, None),
            OP_STREAM_START => {
                (self.running, self.fed) = (true, false);
                (E_OK, None)
            }
            OP_STREAM_STOP => {
                self.running = false;
                self.queue.clear();
                (E_OK, None)
            }
            OP_OUTPUT_STATUS => (E_OK, Some(if gone { NO_DEVICE } else { READY })),
            _ => (E_INVAL, None),
        };
        let extra = if verdict.is_some() { 12 } else { 0 };
        let n = HDR_LEN + 4 + extra;
        rx[..HDR_LEN].copy_from_slice(&tx[..HDR_LEN]);
        rx[16..20].copy_from_slice(&((4 + extra) as u32).to_le_bytes());
        rx[HDR_LEN..HDR_LEN + 4].copy_from_slice(&status.to_le_bytes());
        if let Some(v) = verdict {
            let b = &mut rx[HDR_LEN + 4..n];
            b.fill(0);
            b[0..4].copy_from_slice(&v.to_le_bytes());
            // One speaker output, plugged.
            (b[8], b[9]) = (1, 1);
        }
        n
    }

    /// Queued whole or refused whole, as both drivers take a chunk.
    fn take(&mut self, pcm: &[u8]) -> i32 {
        let samples = pcm.len() / 2;
        if self.queue.len() + samples > self.cap_samples {
            return E_AGAIN;
        }
        self.queue.extend(pcm.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])));
        self.fed = true;
        E_OK
    }
}

struct Machine {
    now: u64,
    hda: Driver,
    usb: Option<Driver>,
    calls: u64,
}

thread_local! {
    static M: RefCell<Machine> = RefCell::new(Machine::fresh(true));
}

impl Machine {
    fn fresh(usb: bool) -> Self {
        let usb = usb.then(|| Driver::new(USB_QUEUE_BYTES));
        Machine { now: 0, hda: Driver::new(HDA_QUEUE_BYTES), usb, calls: 0 }
    }

    fn driver(&mut self, port: u32) -> Option<&mut Driver> {
        match port {
            HDA => Some(&mut self.hda),
            USB => self.usb.as_mut(),
            _ => None,
        }
    }

    fn advance(&mut self, ms: u64) {
        for _ in 0..ms {
            self.now += 1;
            self.hda.tick();
            if let Some(u) = self.usb.as_mut() {
                u.tick();
            }
        }
    }
}

/// A new machine on this thread at time 0: HD Audio, and a USB driver with
/// a device plugged in when `usb`.
pub fn reset(usb: bool) {
    M.with(|m| *m.borrow_mut() = Machine::fresh(usb));
}

pub fn now() -> u64 {
    M.with(|m| m.borrow().now)
}

/// Let `ms` pass, the devices playing what they hold.
pub fn advance(ms: u64) {
    M.with(|m| m.borrow_mut().advance(ms));
}

/// Pull the USB device, or plug it back with `Plug::In`.
pub fn plug(state: Plug) {
    M.with(|m| m.borrow_mut().usb.as_mut().expect("a USB driver").plug = state);
}

/// Look at a driver.
pub fn with<R>(port: u32, f: impl FnOnce(&mut Driver) -> R) -> R {
    M.with(|m| f(m.borrow_mut().driver(port).expect("a driver on the port")))
}

/// The calls the server made to its drivers.
pub fn calls() -> u64 {
    M.with(|m| m.borrow().calls)
}

/// The port a driver's name is registered on.
pub fn lookup(name: &[u8]) -> Option<u32> {
    M.with(|m| match name {
        b"driver.hda0" => Some(HDA),
        b"driver.usb_audio0" => m.borrow().usb.as_ref().map(|_| USB),
        _ => None,
    })
}

/// One call: the reply's length, or 0 when the driver gave none, after the
/// call's timeout.
pub fn ipc_call(port: u32, tx: &[u8], rx: &mut [u8]) -> usize {
    M.with(|m| {
        let mut m = m.borrow_mut();
        m.calls += 1;
        let got = m.driver(port).map_or(0, |d| d.answer(tx, rx));
        if got == 0 {
            m.advance(CALL_TIMEOUT_MS);
        }
        got
    })
}
