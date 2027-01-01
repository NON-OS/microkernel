// NONOS Operating System (AGPL-3.0-or-later)
//! Damaged copies of the real blobs: every one is refused or walked to an
//! end, and nothing panics. Overflow checks are on in these runs, so an
//! unchecked add in the parser fails here rather than wrapping.

use crate::arch::fdt::Fdt;
use crate::exercise;
use crate::fixtures::ALL;

fn word(blob: &[u8], field: usize) -> usize {
    u32::from_be_bytes(blob[field * 4..field * 4 + 4].try_into().unwrap()) as usize
}

#[test]
fn every_proper_prefix_of_the_structure_is_refused() {
    for blob in ALL {
        let size = word(blob, 9);
        for cut in (0..size).step_by(4) {
            let mut short = blob.to_vec();
            short[36..40].copy_from_slice(&(cut as u32).to_be_bytes());
            assert!(Fdt::from_bytes(&short).is_err(), "cut at {cut} accepted");
        }
        assert!(Fdt::from_bytes(blob).is_ok());
    }
}

#[test]
fn every_truncated_blob_is_refused() {
    for blob in ALL {
        for len in 0..blob.len() {
            assert!(Fdt::from_bytes(&blob[..len]).is_err());
        }
    }
}

/// The values that most often change what a byte means: zero, all ones, and
/// one bit flipped; each once, and not the byte as it was.
fn damage(original: u8) -> impl Iterator<Item = u8> {
    let values = [0x00, 0xff, original ^ 0x01, original ^ 0x80];
    let first = move |i: usize| !values[..i].contains(&values[i]);
    (0..4).filter(move |&i| values[i] != original && first(i)).map(move |i| values[i])
}

/// Every reader over `blob` with each byte of `bytes` damaged in turn, the
/// bytes shared out over the cores.
fn sweep(blob: &[u8], bytes: std::ops::Range<usize>) {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|s| {
        for first in 0..cores {
            let bytes = bytes.clone().skip(first).step_by(cores);
            s.spawn(move || {
                let mut copy = blob.to_vec();
                for at in bytes {
                    for value in damage(blob[at]) {
                        copy[at] = value;
                        exercise::all(&copy);
                    }
                    copy[at] = blob[at];
                }
            });
        }
    });
}

#[test]
fn each_damage_is_done_once_and_is_one() {
    for original in 0..=u8::MAX {
        let done: Vec<u8> = damage(original).collect();
        for value in [0x00, 0xff, original ^ 0x01, original ^ 0x80] {
            let times = done.iter().filter(|&&d| d == value).count();
            assert_eq!(times, usize::from(value != original), "{original:#x} to {value:#x}");
        }
    }
}

#[test]
fn single_byte_damage_never_panics() {
    for blob in ALL {
        let start = word(blob, 2);
        sweep(blob, start..start + word(blob, 9));
    }
}

#[test]
fn header_damage_never_panics() {
    for blob in ALL {
        sweep(blob, 0..40);
    }
}
