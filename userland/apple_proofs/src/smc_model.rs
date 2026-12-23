// NONOS Operating System (AGPL-3.0-or-later)
//! A model SMC behind smc.rs's protocol, written from AsahiLinux/linux's
//! macsmc.c and not from the constants of the driver: keys with a size and
//! bytes, answered in the message. It takes only reads that fit one. It can
//! lose a command, answer late, with another id or another size, or refuse.

use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, PartialEq)]
pub enum Fault {
    Lose,
    /// Keep the answer in `held`.
    Late,
    WrongId,
    WrongSize,
    Refuse,
}

pub struct Model {
    pub keys: HashMap<[u8; 4], Vec<u8>>,
    /// Faults by key, each used once.
    pub faults: HashMap<[u8; 4], VecDeque<Fault>>,
    pub dead: bool,
    pub to_ap: VecDeque<u64>,
    pub held: VecDeque<u64>,
    /// Every key asked for.
    pub log: Vec<[u8; 4]>,
}

impl Model {
    /// A laptop on its battery: 11.98 V, 57 %, the lid open.
    pub fn laptop() -> Self {
        let keys: [(&[u8; 4], &[u8]); 8] = [
            (b"B0AV", &11_980u16.to_le_bytes()),
            (b"BUIC", &[57]),
            (b"CH0R", &[0; 4]),
            (b"CHCE", &[0]),
            (b"CHCC", &[0]),
            (b"CHIS", &[0; 4]),
            (b"MSLD", &[0]),
            (b"bHLD", &[0; 4]),
        ];
        Model {
            keys: keys.into_iter().map(|(k, v)| (*k, v.to_vec())).collect(),
            faults: HashMap::new(),
            dead: false,
            to_ap: VecDeque::new(),
            held: VecDeque::new(),
            log: Vec::new(),
        }
    }

    /// The same on a charger.
    pub fn plugged() -> Self {
        let mut m = Model::laptop();
        m.set(b"CHCE", &[1]);
        m.set(b"CHCC", &[1]);
        m.set(b"CHIS", &[3, 0, 0, 0]);
        m.set(b"AC-i", &3_000u16.to_le_bytes());
        m
    }

    pub fn set(&mut self, key: &[u8; 4], bytes: &[u8]) {
        self.keys.insert(*key, bytes.to_vec());
    }

    pub fn fault(&mut self, key: &[u8; 4], f: Fault) {
        self.faults.entry(*key).or_default().push_back(f);
    }

    pub fn send(&mut self, msg: u64) {
        let b = msg.to_le_bytes();
        let (id, size) = (b[1] >> 4, b[2]);
        let key = [b[7], b[6], b[5], b[4]];
        assert!(b[0] == 0x10 && b[3] == 0 && (1..=4).contains(&size), "not a short read: {msg:#x}");
        self.log.push(key);
        let answer = |result: u8, size: u8, data: u32| {
            u64::from(result) | u64::from(id) << 12 | u64::from(size) << 16 | u64::from(data) << 32
        };
        if self.dead {
            return;
        }
        let Some(bytes) = self.keys.get(&key) else {
            return self.to_ap.push_back(answer(0x84, 0, 0));
        };
        let mut word = [0xee; 4];
        word[..bytes.len()].copy_from_slice(bytes);
        let good = answer(0, bytes.len() as u8, u32::from_le_bytes(word));
        match self.faults.get_mut(&key).and_then(VecDeque::pop_front) {
            None => self.to_ap.push_back(good),
            Some(Fault::Lose) => {}
            Some(Fault::Late) => self.held.push_back(good),
            Some(Fault::WrongId) => self.to_ap.push_back(good ^ (1 << 12)),
            Some(Fault::WrongSize) => self.to_ap.push_back(good + (1 << 16)),
            Some(Fault::Refuse) => self.to_ap.push_back(answer(0x85, 0, 0)),
        }
    }
}
