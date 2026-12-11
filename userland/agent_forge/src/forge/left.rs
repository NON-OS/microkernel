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

//! A run of a folder that did not reach its end, by a crash, a power cut
//! or a reboot, is taken up where its log stops, not started again: the
//! next build of the folder goes on in the same run when the code is the
//! code that run started from and the models are the models it was made
//! with. A run marks its start and its end beside its log; one whose log
//! does not replay is closed, and the build starts afresh.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use agent_graph::hash::{hex, seal_root};
use agent_graph::parse;

use super::config::Config;
use super::error::ForgeError;
use super::folder::next_run;
use super::hall::{run_shown, HALL};
use super::resume::resume_project;
use super::run::{run_project, Order, Outcome};
use super::setup::start;
use crate::cli::seal_root_of;
use crate::engine::Engine;
use crate::purse::Keyring;

const START: &str = "start";
const ENDED: &str = "ended";

/// Runs the agents on the folder: the run left unfinished, or a new one.
pub fn run_folder<E: Engine>(
    engine: &mut E,
    keyring: &mut dyn Keyring,
    cfg: &Config,
    folder: &Path,
    order: &Order,
) -> Result<(Outcome, PathBuf), String> {
    let from = hex(&start(order).hash());
    if let Some(run) = left(folder, &from, cfg) {
        cfg.tell(&format!("going on with {}, which was left unfinished", run.display()));
        match resume_project(engine, keyring, cfg, &run, order) {
            Err(ForgeError::Resume(why)) => cfg.tell(&format!("it cannot go on: {why}")),
            Err(ForgeError::Refused(_)) => cfg.tell("its log does not replay"),
            other => return ended(other, run),
        }
        fs::write(run.join(ENDED), b"").map_err(|e| e.to_string())?;
    }
    let run = next_run(folder);
    begin(&run, &from, cfg).map_err(|e| e.to_string())?;
    // The plan the hall showed is built when it was made for these tests;
    // tests the user changed since are planned for afresh.
    let shown = fs::read(folder.join(HALL).join("graph.txt")).ok();
    let same = shown.and_then(|g| parse(&g).ok()).map(|g| seal_root(&g.seals));
    let outcome = match same == Some(seal_root_of(order.seals)) {
        true => run_shown(engine, keyring, cfg, (folder, &run), order),
        false => run_project(engine, keyring, cfg, &run, order),
    };
    ended(outcome, run)
}

/// A run that came to an outcome is marked ended; one stopped by an error
/// is left to be taken up.
fn ended(outcome: Result<Outcome, ForgeError>, run: PathBuf) -> Result<(Outcome, PathBuf), String> {
    let outcome = outcome.map_err(|e| e.to_string())?;
    fs::write(run.join(ENDED), b"").map_err(|e| e.to_string())?;
    Ok((outcome, run))
}

/// Marks the run begun: the tree it starts from and the models it asks.
fn begin(run: &Path, from: &[u8], cfg: &Config) -> io::Result<()> {
    fs::create_dir_all(run)?;
    if let Some(pins) = &cfg.pins {
        fs::write(run.join("models.lock"), pins)?;
    }
    fs::write(run.join(START), from)
}

/// The last run of the folder, when it began from the tree `from`, with
/// the models of `cfg`, and has a log but no end.
fn left(folder: &Path, from: &[u8], cfg: &Config) -> Option<PathBuf> {
    let at = |n: u32| folder.join(format!(".forge/run-{n}"));
    let last = (1u32..).find(|n| !at(*n).exists())?.checked_sub(1).filter(|n| *n > 0)?;
    let run = at(last);
    let has = |name: &str| run.join(name).exists();
    if has(ENDED) || !["log.ntge", "graph.txt", "plan.txt"].iter().all(|name| has(name)) {
        return None;
    }
    let models = match (&cfg.pins, fs::read_to_string(run.join("models.lock"))) {
        (Some(pins), Ok(kept)) => *pins == kept,
        _ => true,
    };
    (models && fs::read(run.join(START)).ok()? == from).then_some(run)
}
