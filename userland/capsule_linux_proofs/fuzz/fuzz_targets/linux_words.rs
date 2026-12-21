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

//! Any bytes as the struct sched_attr a guest hands sched_setattr and as a
//! program's kept closure, through the shipped code (call/sched/attr_word.rs,
//! file/store/pack/closure.rs): no nice value a process is let keep is lower
//! than the one it has, and a closure reads back to the names it keeps.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::calls::sched_attr::{self as attr, Bad};
use nonos_capsule_linux_proofs::linux::file::pack::closure;

fn sched(raw: u32, nice_now: i64, b: &[u8]) {
    let Ok(n) = attr::size(raw % 5000) else { return };
    let mut word = b.to_vec();
    word.resize(n, 0);
    let a = match attr::decode(&word) {
        Ok(a) => a,
        Err(e) => return assert!(matches!(e, Bad::Big | Bad::Invalid)),
    };
    assert!((-20..=19).contains(&a.nice));
    if let Ok(Some(nice)) = attr::judge(&a, nice_now) {
        assert!(nice >= nice_now && nice == a.nice as i64);
    }
    let (out, len) = attr::encode(nice_now.clamp(-20, 19), n);
    assert_eq!(len, n.min(attr::VER1));
    assert_eq!(u32::from_le_bytes(out[..4].try_into().unwrap()) as usize, len);
}

fn kept(b: &[u8]) {
    let Some(names) = closure::decode(b) else { return };
    let lines: Vec<&[u8]> = b.split(|&c| c == b'\n').filter(|l| !l.is_empty()).collect();
    assert_eq!(names.iter().map(|n| n.as_bytes()).collect::<Vec<_>>(), lines);
    let again = closure::encode(&names).unwrap();
    assert_eq!(closure::decode(&again), Some(names));
    assert!(again.len() <= b.len());
}

fuzz_target!(|data: &[u8]| {
    let Some((h, b)) = data.split_first_chunk::<5>() else { return };
    if h[0] & 1 == 0 {
        sched(u32::from_le_bytes([h[1], h[2], 0, 0]), i64::from(h[3] as i8) % 21, b);
    } else {
        kept(b);
    }
});
