// NONOS Operating System (AGPL-3.0-or-later)
//! The matcher answers over a whole device list, by machine: for storage,
//! network and display controllers, how many machines have at least one the
//! kernel would start a driver for.

use std::collections::{BTreeMap, BTreeSet};

use crate::outcome::Outcome;
use crate::pci::{matched, Function};

/// PCI base classes the summary counts, with their names.
pub const KINDS: [(u8, &str); 3] = [(0x01, "storage"), (0x02, "network"), (0x03, "display")];

#[derive(Default)]
pub struct Summary {
    pub functions: usize,
    pub taken: usize,
    pub refused: BTreeMap<&'static str, usize>,
    pub panics: Vec<String>,
    pub machines: BTreeSet<String>,
    /// Per kind: the machines with such a controller, and those with one claimed.
    pub kinds: BTreeMap<&'static str, (BTreeSet<String>, BTreeSet<String>)>,
    pub lines: String,
}

pub fn summarise(list: &[Function]) -> Summary {
    let mut s = Summary::default();
    for f in list {
        s.functions += 1;
        s.machines.insert(f.hwid.clone());
        let o = matched(f);
        let kind = KINDS.iter().find(|(c, _)| *c == f.class).map(|(_, k)| *k);
        if let Some(k) = kind {
            s.kinds.entry(k).or_default().0.insert(f.hwid.clone());
        }
        match &o {
            Outcome::Taken(_) => {
                s.taken += 1;
                if let Some(k) = kind {
                    s.kinds.entry(k).or_default().1.insert(f.hwid.clone());
                }
            }
            Outcome::Refused(name) => *s.refused.entry(name).or_default() += 1,
            Outcome::Panicked(why) => s.panics.push(format!("{} {}: {why}", f.hwid, f.address)),
        }
        s.lines.push_str(&format!(
            "{}\t{}\t{:02x}{:02x}{:02x}\t{:04x}:{:04x}\t{o}\n",
            f.report, f.address, f.class, f.subclass, f.progif, f.vendor, f.device
        ));
    }
    s
}
