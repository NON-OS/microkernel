// NONOS Operating System (AGPL-3.0-or-later)

//! A Roughtime server for the tests: it writes messages as section 4 of
//! RFC 10049 lays them out and signs answers with keys
//! made from fixed seeds here, so every check of `verify` can be reached
//! with an answer that is right but for the one thing under test.

use crate::roughtime::tag::*;
use nonos_ed25519::{sign, KeyPair};
use nonos_hash::Sha512;

/// A message of `pairs`, sorted by tag as section 4.2 asks.
pub fn message(pairs: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut pairs = pairs.to_vec();
    pairs.sort_by_key(|p| p.0);
    let mut out = (pairs.len() as u32).to_le_bytes().to_vec();
    let mut at = 0u32;
    for (_, v) in &pairs[..pairs.len() - 1] {
        at += v.len() as u32;
        out.extend_from_slice(&at.to_le_bytes());
    }
    pairs.iter().for_each(|(t, _)| out.extend_from_slice(&t.to_le_bytes()));
    pairs.iter().for_each(|(_, v)| out.extend_from_slice(v));
    out
}

pub fn h(prefix: u8, a: &[u8], b: &[u8]) -> [u8; 32] {
    let mut s = Sha512::new();
    s.update(&[prefix]);
    s.update(a);
    s.update(b);
    let mut out = [0u8; 32];
    out.copy_from_slice(&s.finalize()[..32]);
    out
}

fn signed(kp: &KeyPair, context: &[u8], value: &[u8]) -> Vec<u8> {
    let mut msg = context.to_vec();
    msg.extend_from_slice(value);
    sign(kp, &msg).to_bytes().to_vec()
}

/// What the server puts in one answer; each test changes one field.
pub struct Answer {
    pub long_term: KeyPair,
    pub online: KeyPair,
    pub nonce: [u8; 32],
    pub ty: u32,
    pub ver: u32,
    pub radi: u32,
    pub midp: u64,
    pub window: (u64, u64),
    pub index: u32,
    pub path: Vec<[u8; 32]>,
    pub root: [u8; 32],
    /// The context strings it signs under, RFC 10049 section 5.2.1 unless changed.
    pub contexts: (&'static [u8], &'static [u8]),
}

impl Answer {
    /// An answer to `request`, alone in its tree, at 2026-12-20 00:00:00.
    pub fn to(request: &[u8], nonce: [u8; 32]) -> Self {
        Answer {
            long_term: KeyPair::from_seed([7; 32]),
            online: KeyPair::from_seed([9; 32]),
            nonce,
            ty: 1,
            ver: 1,
            radi: 3,
            midp: 1_798_416_000,
            window: (1_798_000_000, 1_799_000_000),
            index: 0,
            path: Vec::new(),
            root: h(0x00, request, &[]),
            contexts: (
                b"Roughtime v1 delegation signature\0",
                b"Roughtime v1 response signature\0",
            ),
        }
    }

    pub fn bytes(&self) -> Vec<u8> {
        let dele = message(&[
            (PUBK, self.online.public.to_vec()),
            (MINT, self.window.0.to_le_bytes().to_vec()),
            (MAXT, self.window.1.to_le_bytes().to_vec()),
        ]);
        let cert = message(&[(SIG, signed(&self.long_term, self.contexts.0, &dele)), (DELE, dele)]);
        let srep = message(&[
            (VER, self.ver.to_le_bytes().to_vec()),
            (RADI, self.radi.to_le_bytes().to_vec()),
            (MIDP, self.midp.to_le_bytes().to_vec()),
            (VERS, 1u32.to_le_bytes().to_vec()),
            (ROOT, self.root.to_vec()),
        ]);
        message(&[
            (SIG, signed(&self.online, self.contexts.1, &srep)),
            (NONC, self.nonce.to_vec()),
            (TYPE, self.ty.to_le_bytes().to_vec()),
            (PATH, self.path.concat()),
            (SREP, srep),
            (CERT, cert),
            (INDX, self.index.to_le_bytes().to_vec()),
        ])
    }
}
