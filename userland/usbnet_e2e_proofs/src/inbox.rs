// NONOS Operating System (AGPL-3.0-or-later)
//! What the loop of the driver waits on: the requests of net.core, which
//! the proof hands over from its own thread.

use std::panic::resume_unwind;
use std::sync::mpsc::{Receiver, Sender};

use driver_host::{play, Callers};

use crate::cable::Cable;
use crate::host::Host;

/// The pid the requests of net.core come from.
const NET_CORE: u32 = 77;

pub enum Said {
    Reply(Vec<u8>),
    Waiting,
}

/// The proof is over: thrown out of the loop, which has no end of its own.
pub struct Ended;

/// One clock for both sides, that of net.core: bring this thread up to it.
pub fn follow_clock() {
    let behind = nonos_libc::mk_uptime_ms() - driver_host::mk_uptime_ms();
    driver_host::advance(u64::try_from(behind).expect("the clock went back"));
}

/// Have driver.xhci0 found from now on.
pub fn register(host: &mut Option<Host>) {
    if let Some(mut host) = host.take() {
        play(move |req| Some(host.answer(req)));
    }
}

pub struct NetCore {
    /// driver.xhci0, until it registers.
    pub host: Option<Host>,
    pub cable: Cable,
    pub asked: Receiver<Option<Vec<u8>>>,
    pub said: Sender<Said>,
}

impl Callers for NetCore {
    fn next(&mut self, wait_ms: u64) -> Option<(u32, Vec<u8>)> {
        loop {
            let _ = self.said.send(Said::Waiting);
            let Ok(req) = self.asked.recv() else { resume_unwind(Box::new(Ended)) };
            follow_clock();
            if !self.cable.look().no_host {
                register(&mut self.host);
            }
            // A wait of 0 has no end but a request.
            if req.is_some() || wait_ms != 0 {
                return req.map(|req| (NET_CORE, req));
            }
        }
    }

    fn replied(&mut self, to: u32, reply: &[u8]) {
        assert_eq!(to, NET_CORE);
        let _ = self.said.send(Said::Reply(reply.to_vec()));
    }
}
