// NONOS Operating System (AGPL-3.0-or-later)
//! SMC power off and restart under any answers, timeouts and requests: it
//! never panics; it writes at most the notice and then the act, each with
//! its value; it is taken only after the act was sent; and an end is final.

#![no_main]

use apple_proofs::apple::smc::*;
use apple_proofs::apple::smc_power::*;
use libfuzzer_sys::fuzz_target;

const SRAM: (u64, u64) = (0x2_3fe0_0000, 0x10_0000);

fuzz_target!(|data: &[u8]| {
    let Some((&first, ops)) = data.split_first() else { return };
    let mut s = Smc::new(SRAM);
    let power = if first & 1 == 0 { Power::Off } else { Power::Restart };
    let mut q = Sequence::new(power);
    let (mut writes, mut acted) = (0, false);
    for op in ops.chunks_exact(9) {
        let v = u64::from_le_bytes(op[1..9].try_into().unwrap());
        let before = q.stage();
        match op[0] % 3 {
            0 => q.answered(s.inbound(v)),
            1 => {
                if let Some(w) = q.next(&mut s) {
                    writes += 1;
                    let want = if before == Stage::Notice { power.notice() } else { power.act() };
                    assert_eq!(w.shmem, shmem_value(want));
                    assert_eq!((w.msg >> 32) as u32, MBSE);
                    assert!(writes <= 2, "more than the notice and the act");
                    acted |= before == Stage::Act;
                }
            }
            _ => q.timed_out(&mut s),
        }
        if matches!(before, Stage::Taken | Stage::Failed(_)) {
            assert_eq!(q.stage(), before, "an end left");
        }
        if q.stage() == Stage::Taken {
            assert!(acted, "taken without the act sent");
        }
    }
});
