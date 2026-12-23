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

//! What the look for further accounts says of itself: how far it came, what
//! it looked for, and what to press. Nothing is called unused that could
//! not be read.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::scan::GAP;
use super::scan_run::{Beyond, Phase, Scan};
use crate::wallet::chain;
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::send::sender::{SETTLE_BRANCHED, SETTLE_INDEX};
use crate::wallet::state::State;

/// The label of the button that begins, stops or goes on with the look.
pub fn button(state: &State) -> &'static str {
    match here(state) {
        None => "Look for accounts",
        Some(s) => match s.phase {
            Phase::Running => "Stop looking",
            Phase::Stopped | Phase::Unread | Phase::KeyringSilent => "Go on looking",
            Phase::Done if s.walk.at_the_end() => "Look again",
            Phase::Done => "Look further",
        },
    }
}

/// The look on the network picked now.
fn here(state: &State) -> Option<&Scan> {
    state.acct.scan.as_ref().filter(|s| s.chain == chain::current().id)
}

/// The paragraphs of the Accounts screen; none before a look began.
pub fn lines(state: &State) -> Vec<String> {
    let Some(s) = here(state) else { return Vec::new() };
    let (n, net) = (s.walk.looked(), chain::named(s.chain));
    let found = match s.found {
        0 => String::new(),
        1 => String::from(" One account was found and is in the list."),
        k => format!(" {k} accounts were found and are in the list."),
    };
    let mut out = Vec::new();
    out.push(match s.phase {
        Phase::Running if state.net.link.rpc_chain_ok => {
            format!("Looking for used accounts on {net}: {n} addresses looked at.{found}")
        }
        Phase::Running => format!(
            "Looking for used accounts on {net} waits for the network: {n} addresses looked \
             at.{found}"
        ),
        Phase::Stopped => format!("Stopped after {n} addresses on {net}.{found}"),
        Phase::Unread => format!(
            "The next accounts could not be checked: {net} did not answer. {n} addresses were \
             looked at before.{found}"
        ),
        Phase::KeyringSilent => format!(
            "The next accounts could not be checked: the keyring did not answer. {n} addresses \
             were looked at before.{found}"
        ),
        Phase::Done if s.found == 0 && s.beyond.is_empty() && s.settle.is_none() => format!(
            "No other account of these words was used on {net}. Looked for, at {n} addresses: \
             a transaction sent, ETH, NOX and USDC. To open one all the same, press Add account."
        ),
        Phase::Done => format!("{n} addresses were looked at on {net}.{found}"),
    });
    if s.phase == Phase::Done {
        out.push(match s.walk.at_the_end() {
            true => String::from("No account further out can be opened here."),
            false => format!(
                "Each path was left after {GAP} unused addresses in a row. If you know of an \
                 account further out, look further."
            ),
        });
    }
    if let Some(address) = &s.settle {
        out.push(format!(
            "{} was used too. It is the Private side's own account, so it is not in this list: \
             Receive on the Private side shows it. Any wallet that takes the same words opens it.",
            beyond(&(SETTLE_INDEX, SETTLE_BRANCHED, *address))
        ));
    }
    if !s.beyond.is_empty() {
        out.push(String::from(
            "These were used too, and the list has no room for them. Any wallet that takes the \
             same words and the path opens them.",
        ));
        out.extend(s.beyond.iter().map(beyond));
    }
    out
}

fn beyond((index, branched, address): &Beyond) -> String {
    let path = match branched {
        true => format!("m/44'/60'/{index}'/0/0"),
        false => format!("m/44'/60'/0'/0/{index}"),
    };
    format!("{} at {path}", checksummed_text(address))
}

/// What Home says while the look is not over, or found what it cannot list.
pub fn home(state: &State) -> Option<(&'static str, String)> {
    let s = here(state)?;
    let see = "See Accounts in Settings.";
    match s.phase {
        _ if !s.beyond.is_empty() => Some((
            "More accounts than the list holds",
            format!("Used accounts are not listed. {see}"),
        )),
        Phase::Running => Some((
            "Looking for more accounts",
            format!("{} addresses looked at. {see}", s.walk.looked()),
        )),
        Phase::Stopped | Phase::Unread | Phase::KeyringSilent => {
            Some(("Not every account was looked for", format!("Some may hold money. {see}")))
        }
        Phase::Done => None,
    }
}
