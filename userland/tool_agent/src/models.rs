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

/// Why no engine.tide answers this agent, as its wire says it (nonos.rs).
pub const NOT_RUNNING: &str = "engine.tide is not running on this machine";

/// What a person reads when no coder opened, from why each tier was
/// refused: one plain sentence. A tier that is there and did not fit says
/// more than the tiers that are not there at all.
pub fn none_opened(refused: &[&str]) -> &'static str {
    use tide_abi::{errno, Op};
    let missing = agent_run::errno_line(Op::OpenModel, errno::ENOENT);
    let no_memory = agent_run::errno_line(Op::OpenModel, errno::ENOMEM);
    if refused.contains(&no_memory) {
        "This machine has too little memory for a coder model, so nothing was started."
    } else if !refused.is_empty() && refused.iter().all(|w| *w == missing) {
        "No coder model is on this machine, so nothing was started."
    } else if refused.contains(&NOT_RUNNING) {
        "engine.tide is not running, so nothing was started."
    } else {
        "engine.tide opened no coder model, so nothing was started."
    }
}

/// The coder to use, of the tiers in `order`: the largest that engine.tide
/// holds in memory, since a streamed model reads the whole of itself from the
/// drive for every token; the largest streamed one only when none is held,
/// or when it is the one tier asked for. Each tier tried is said on `say`,
/// and each opened and not used is closed. When none opened, the sentence
/// of none_opened.
pub fn choose(
    order: &[&'static str],
    opener: &mut dyn Opener,
    say: &mut dyn FnMut(String),
) -> Result<(&'static str, bool), &'static str> {
    let mut streamed: Option<&'static str> = None;
    let mut refused: Vec<&'static str> = Vec::new();
    for &tier in order {
        match opener.open(tier) {
            Err(why) => {
                say(format!("{tier}: {why}"));
                refused.push(why);
            }
            Ok(false) => {
                if let Some(s) = streamed.take() {
                    opener.close(s);
                }
                say(format!("{tier}: held in memory"));
                return Ok((tier, false));
            }
            Ok(true) if order.len() == 1 => {
                say(format!("{tier}: streamed from the drive, as asked"));
                return Ok((tier, true));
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
    match streamed {
        Some(s) => {
            say(format!("{s}: no smaller model is held, so the streamed one is used"));
            Ok((s, true))
        }
        None => Err(none_opened(&refused)),
    }
}
