// NONOS Operating System (AGPL-3.0-or-later)
//! The protocol of the SMC under any messages from the SMC and any requests: it
//! never panics; it is ready only after a shared buffer wholly in SRAM;
//! never two commands out; an answer is taken only for the command out and
//! with its id; and every command sent fits its fields.

#![no_main]

use apple_proofs::apple::smc::*;
use libfuzzer_sys::fuzz_target;

const SRAM: (u64, u64) = (0x2_3fe0_0000, 0x10_0000);

fuzz_target!(|data: &[u8]| {
    let mut s = Smc::new(SRAM);
    let (mut ready, mut out): (bool, Option<u64>) = (false, None);
    for op in data.chunks_exact(9) {
        let v = u64::from_le_bytes(op[1..9].try_into().unwrap());
        match op[0] % 4 {
            0 => match s.inbound(v) {
                Ok(Inbound::Ready { shmem_offset }) => {
                    assert!(!ready && shmem_offset + SHMEM_SIZE <= SRAM.1);
                    ready = true;
                }
                Ok(Inbound::Answer { .. }) | Err(SmcError::Refused(_)) => {
                    let sent = out.take().expect("an answer with nothing out");
                    assert_eq!((v >> 12) & 0xf, (sent >> 12) & 0xf, "another command's answer");
                }
                Ok(_) | Err(_) => {}
            },
            1 | 2 => {
                let r = if op[0] % 4 == 1 {
                    s.read_key(v as u32, op[1].into())
                } else {
                    s.write_key(v as u32, op[2].into())
                };
                if let Ok(m) = r {
                    assert!(ready && out.is_none(), "a command while not ready or busy");
                    assert_eq!((m >> 32) as u32, v as u32);
                    out = Some(m);
                }
            }
            _ => {
                s.timed_out();
                out = None;
            }
        }
    }
});
