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

//! The coder models the agent asks for, largest first, each named by the
//! digest of its first file in the signed model set (tide_engine catalogue):
//! engine.tide opens only what the set lists, and the agent reads none of
//! the files itself.

use tide_engine::catalogue::MODELS;

/// The coder tiers, largest first.
pub const TIERS: [&str; 4] = ["coder-32b", "coder-14b", "coder-7b", "coder-1.5b"];

/// The digest engine.tide opens `tier` by: that of its first file.
pub fn digest(tier: &str) -> Option<[u8; 32]> {
    MODELS.iter().find(|e| e.tier == tier).and_then(|e| e.digest())
}

/// The bytes of all the files of `tier`.
pub fn bytes(tier: &str) -> u64 {
    MODELS.iter().filter(|e| e.tier == tier).map(|e| e.bytes).sum()
}

/// The tiers to try, in order: the one chosen alone, or all, largest first.
pub fn order(chosen: Option<&'static str>) -> Vec<&'static str> {
    match chosen {
        Some(t) => vec![t],
        None => TIERS.to_vec(),
    }
}

/// What opening a tier gave: whether engine.tide streams it from the drive.
pub trait Opener {
    /// Opens `tier`: Ok(true) when it is streamed, Ok(false) when held.
    fn open(&mut self, tier: &'static str) -> Result<bool, &'static str>;
    /// Closes `tier`, opened before.
    fn close(&mut self, tier: &'static str);
}

/// The coder to use, of the tiers in `order`: the largest that engine.tide
/// holds in memory, since a streamed model reads the whole of itself from the
/// drive for every token; the largest streamed one only when none is held,
/// or when it is the one tier asked for. Each tier tried is said on `say`,
/// and each opened and not used is closed.
pub fn choose(
    order: &[&'static str],
    opener: &mut dyn Opener,
    say: &mut dyn FnMut(String),
) -> Option<(&'static str, bool)> {
    let mut streamed: Option<&'static str> = None;
    for &tier in order {
        match opener.open(tier) {
            Err(why) => say(format!("{tier}: {why}")),
            Ok(false) => {
                if let Some(s) = streamed.take() {
                    opener.close(s);
                }
                say(format!("{tier}: held in memory"));
                return Some((tier, false));
            }
            Ok(true) if order.len() == 1 => {
                say(format!("{tier}: streamed from the drive, as asked"));
                return Some((tier, true));
            }
            Ok(true) => {
                if streamed.is_none() {
                    say(format!("{tier}: streamed from the drive, every token reads the whole model; a held model is looked for"));
                    streamed = Some(tier);
                } else {
                    say(format!("{tier}: streamed from the drive as well"));
                    opener.close(tier);
                }
            }
        }
    }
    streamed.map(|s| {
        say(format!("{s}: no smaller model is held, so the streamed one is used"));
        (s, true)
    })
}
