// NONOS Operating System (AGPL-3.0-or-later)
//! Every table cut short. Each prefix of a fixed table goes to its decoder
//! as a slice of exactly that many bytes, with the header length field
//! still claiming the whole table, so a decoder that trusted the field over
//! the slice would read past the end and panic here. A definition block is
//! cut the same way, with its length and checksum made to agree with the
//! cut, so the grammar of the interpreter meets the short body.

use crate::aml;
use crate::corpus::Table;
use crate::outcome::Outcome;
use crate::replay::fixed;

#[derive(Default)]
pub struct Swept {
    pub cases: usize,
    pub panics: Vec<String>,
}

fn note(s: &mut Swept, what: &str, len: usize, o: Outcome) {
    s.cases += 1;
    if let Outcome::Panicked(why) = o {
        s.panics.push(format!("{what} cut to {len}: {why}"));
    }
}

pub fn fixed_prefixes(t: &Table, s: &mut Swept) {
    for len in 0..=t.bytes.len() {
        let cut: Vec<u8> = t.bytes[..len].to_vec();
        if let Some(o) = fixed(&t.sig, &cut) {
            note(s, &t.sig, len, o);
        }
    }
}

/// The block cut to `len` bytes of AML after its 36-byte header, under the
/// signature `sig`, with its length and checksum made to agree.
pub fn resealed(block: &[u8], len: usize, sig: &[u8; 4]) -> Vec<u8> {
    let mut b: Vec<u8> = block[..(36 + len).min(block.len())].to_vec();
    b[..4].copy_from_slice(sig);
    let total = b.len() as u32;
    b[4..8].copy_from_slice(&total.to_le_bytes());
    b[9] = 0;
    let sum = b.iter().fold(0u8, |a, x| a.wrapping_add(*x));
    b[9] = 0u8.wrapping_sub(sum);
    b
}

/// Each cut of a DSDT or SSDT, `step` bytes apart, loaded alone as a DSDT
/// would be (an SSDT is renamed so the order rule of the interpreter admits it).
pub fn block_cuts(t: &Table, step: usize, s: &mut Swept) {
    if t.bytes.len() < 36 {
        return;
    }
    let body = t.bytes.len() - 36;
    for len in (0..=body).step_by(step.max(1)) {
        let b = resealed(&t.bytes, len, b"DSDT");
        let o = std::panic::catch_unwind(|| aml::load(&[b])).map_or_else(
            |_| Outcome::Panicked("the interpreter panicked".to_string()),
            |mut v| v.pop().unwrap_or(Outcome::Refused("aml-not-reached")),
        );
        note(s, &t.sig, len, o);
    }
}
