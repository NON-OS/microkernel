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

//! The registry steps of a signed install, read from install.rs in the
//! order it makes them, run against the real adopt.rs, reply_owner.rs and
//! unregister.rs with the place refused: wherever install.rs asks the
//! place, the refusal leaves no reply name and the slot free again.

use super::adopt::adopt_endpoint;
use super::table::{claim, clear, free, left, release, teardown, IN_USE};

const INSTALL: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"
);
const REPLY: (&str, u32) = ("endpoint.test.attack.reply", 4955);
const SERVICE: (&str, u32) = ("test.attack", 4954);
const PID: u32 = 9;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Claim,
    Create,
    Adopt,
    Ask,
}

fn marks(text: &str) -> Vec<(usize, Step)> {
    let all = [
        ("claim_reply_name(", Step::Claim),
        ("create_installing(", Step::Create),
        ("adopt_endpoint(params.reply_inbox", Step::Adopt),
        ("place::kept(", Step::Ask),
    ];
    let mut found: Vec<_> =
        all.iter().flat_map(|(m, s)| text.match_indices(m).map(move |(i, _)| (i, *s))).collect();
    found.sort_by_key(|(i, _)| *i);
    found
}

/// The straight path: `run` up to its outcome, the head of that match with
/// `finish` inlined where it is called; and whether the refusal arm gives
/// the unowned name back before its teardown.
fn path() -> (Vec<Step>, bool) {
    let finish_at = INSTALL.find("\nfn finish(").expect("finish");
    let run = &INSTALL[INSTALL.find("pub(crate) fn spawn_measured(").expect("run")..finish_at];
    let outcome = run.find("let outcome = match ").expect("the outcome");
    let head_end = outcome + run[outcome..].find(" {\n").expect("the head");
    let head = &run[outcome..head_end];
    let call = head.find("finish((image, verdict), params, pid, parent)").expect("finish called");
    let mut steps: Vec<Step> = marks(&run[..outcome]).into_iter().map(|(_, s)| s).collect();
    let (before, after) = head.split_at(call);
    steps.extend(marks(before).into_iter().map(|(_, s)| s));
    steps.extend(marks(&INSTALL[finish_at..]).into_iter().map(|(_, s)| s));
    steps.extend(marks(after).into_iter().map(|(_, s)| s));
    let arm = run[head_end..].split("teardown(pid").next().unwrap_or("");
    (steps, arm.contains("forget_reply(params.reply_inbox)"))
}

/// Run `steps` with the place refused; what is left of the reply name.
fn refused(steps: &[Step], forgets: bool) -> (bool, bool) {
    clear();
    for step in steps {
        match step {
            Step::Claim => assert_eq!(claim(REPLY.0, REPLY.1), Ok(())),
            Step::Create => {}
            Step::Adopt => assert_eq!(adopt_endpoint(REPLY.0, PID, 1 << 3), Ok(())),
            Step::Ask => {
                if forgets {
                    let _ = release(REPLY.0, 0);
                }
                teardown(PID, REPLY.0);
                return left(REPLY.0);
            }
        }
    }
    panic!("no ask of the place in {steps:?}");
}

#[test]
fn a_signed_install_refused_at_its_place_leaves_no_reply_name() {
    let _serial = IN_USE.lock().unwrap_or_else(|e| e.into_inner());
    let (steps, forgets) = path();
    for step in [Step::Claim, Step::Create, Step::Adopt, Step::Ask] {
        assert_eq!(steps.iter().filter(|s| **s == step).count(), 1, "{step:?} in {steps:?}");
    }
    let at = |s| steps.iter().position(|t| *t == s);
    assert!(at(Step::Create) < at(Step::Ask), "asked once the child is in the table");
    assert_eq!(refused(&steps, forgets), (false, false), "{steps:?}");
    assert!(free([SERVICE, REPLY]), "the slot is free again");
}

#[test]
fn the_replay_sees_an_ask_before_the_adopt() {
    let _serial = IN_USE.lock().unwrap_or_else(|e| e.into_inner());
    let early = [Step::Claim, Step::Create, Step::Ask, Step::Adopt];
    assert_eq!(refused(&early, false), (true, true));
    assert!(!free([SERVICE, REPLY]));
    assert_eq!(refused(&early, true), (false, false), "unless the arm gives it back");
}
