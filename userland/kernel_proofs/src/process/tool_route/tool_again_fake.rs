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

//! The process table the second step of the tool form reads, faked: one
//! answer per read, and the log of the reads made, in order.

use std::cell::RefCell;

use super::root_cases::{admitted, RUN};
use crate::security::local_build::rules::{CORE_EXEC, LOCAL_CEILING, LOCAL_SIGN, PROCESS_SPAWN};
use crate::security::local_build::tool_admit::{step_one, First};
use crate::security::local_build::tool_again::{step_two, Live, Second};
use crate::security::local_build::tool_trees::{tree_of_name, ToolTree};

pub(super) const HELD: u64 = LOCAL_CEILING | PROCESS_SPAWN | LOCAL_SIGN;
pub(super) const ORDER: [&str; 7] =
    ["same_parent", "start_rule", "under_limit", "run", "authority", "held", "tree"];

#[derive(Clone)]
pub(super) struct Fake {
    pub(super) parent: bool,
    pub(super) rule: bool,
    pub(super) limit: bool,
    pub(super) run: Option<Option<String>>,
    pub(super) auth: Option<u8>,
    pub(super) held: Option<u64>,
    pub(super) tree: Option<&'static ToolTree>,
    pub(super) log: RefCell<Vec<&'static str>>,
}

impl Live for Fake {
    type Auth = u8;
    fn same_parent(&self) -> bool {
        self.log.borrow_mut().push("same_parent");
        self.parent
    }
    fn start_rule(&self) -> bool {
        self.log.borrow_mut().push("start_rule");
        self.rule
    }
    fn under_limit(&self) -> bool {
        self.log.borrow_mut().push("under_limit");
        self.limit
    }
    fn run(&self) -> Option<Option<String>> {
        self.log.borrow_mut().push("run");
        self.run.clone()
    }
    fn authority(&self) -> Option<u8> {
        self.log.borrow_mut().push("authority");
        self.auth
    }
    fn held(&self) -> Option<u64> {
        self.log.borrow_mut().push("held");
        self.held
    }
    fn tree(&self) -> Option<&'static ToolTree> {
        self.log.borrow_mut().push("tree");
        self.tree
    }
}

pub(super) fn good() -> Fake {
    let run = Some(Some(RUN.to_string()));
    let log = RefCell::new(Vec::new());
    let tree = tree_of_name("tool.cc-test");
    Fake { parent: true, rule: true, limit: true, run, auth: Some(7), held: Some(HELD), tree, log }
}

pub(super) fn first() -> First {
    let (asked, _) = &admitted()[0];
    step_one(false, CORE_EXEC, HELD, Some(RUN), asked.len() as u32, || Ok(asked.clone()))
        .expect("an admitted root")
}

/// Step two over `f`, and the reads it made.
pub(super) fn ask(f: &Fake, grants: u64) -> (Result<Second<u8>, i64>, Vec<&'static str>) {
    (step_two(f, &first(), grants), f.log.borrow().clone())
}
