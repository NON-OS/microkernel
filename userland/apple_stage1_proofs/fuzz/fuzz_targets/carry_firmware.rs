// NONOS Operating System (AGPL-3.0-or-later)
//! Any bytes behind the boot evidence, at any alignment: nothing is read
//! past the top of what was loaded; a block found is of its magic and of one
//! byte to its limit, inside what was loaded, and in order; and two blocks
//! put there whole are always found.

#![no_main]

use apple_stage1_proofs::carry_firmware::{find, MANIFEST, TRACKPAD};
use apple_stage1_proofs::firmware_modules::{MAX_FILE, MAX_MANIFEST};
use libfuzzer_sys::fuzz_target;

const BASE: u64 = 0x100_0000_0000;

fn read(o: &[u8], after: u64) -> apple_stage1_proofs::carry_firmware::Firmware {
    let top = BASE + o.len() as u64;
    find(after, top, |at| {
        assert!(at % 8 == 0 && at >= after && at + 16 <= top, "a read outside");
        let i = (at - BASE) as usize;
        o[i..i + 16].try_into().unwrap()
    })
}

fuzz_target!(|data: &[u8]| {
    let Some((&how, data)) = data.split_first() else { return };
    let after = BASE + u64::from(how & 7).min(data.len() as u64);
    // The magics put in, so the walk goes on past them.
    let mut o = data.to_vec();
    let at = (after - BASE).next_multiple_of(8) as usize;
    if let Some(b) = o.get_mut(at..at + 8).filter(|_| how & 8 != 0) {
        b.copy_from_slice(if how & 16 != 0 { &MANIFEST } else { &TRACKPAD });
    }
    let f = read(&o, after);
    let mut end = after;
    for (found, magic, max) in
        [(f.manifest, MANIFEST, MAX_MANIFEST), (f.trackpad, TRACKPAD, MAX_FILE)]
    {
        let Some((at, len)) = found else { continue };
        assert!((1..=max).contains(&len) && at - 16 >= end);
        assert_eq!(o[(at - 16 - BASE) as usize..][..8], magic);
        end = at + len;
    }
    assert_eq!(f.end, end);
    assert!(end <= BASE + o.len() as u64);

    let (m, t) = data.split_at(data.len() / 2);
    if m.is_empty() || m.len() as u64 > MAX_MANIFEST {
        return;
    }
    let mut whole = vec![0; usize::from(how & 7)];
    for (magic, b) in [(MANIFEST, m), (TRACKPAD, t)] {
        whole.resize(whole.len().next_multiple_of(8), 0);
        whole.extend(magic);
        whole.extend((b.len() as u64).to_le_bytes());
        whole.extend(b);
    }
    let f = read(&whole, BASE + u64::from(how & 7));
    let of = |b: Option<(u64, u64)>| b.map(|(at, n)| &whole[(at - BASE) as usize..][..n as usize]);
    assert_eq!((of(f.manifest), of(f.trackpad)), (Some(m), Some(t)));
});
