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

//! From the answer of a planner to a graph: its task lines kept, everything else
//! those of the forge; a refusal returned to the planner; and the one-task plan when
//! no plan can be read.

use agent_forge::forge::{compose, folders, plan, single};
use agent_forge::tree::Tree;
use agent_graph::{parse, Role, Unit};

use crate::project::{config, PROMPT, SEALED, TEST};
use crate::scratch::Scratch;
use crate::script::Script;

fn seals() -> Vec<(String, String)> {
    vec![(SEALED.to_string(), TEST.to_string())]
}

#[test]
fn the_planners_lines_are_kept_and_the_rest_is_the_forges() {
    let answer = "Plan:\n- task add the adding script\n- `writes add src`\n* proves add tests/sealed/test_add.sh\nThat's it.";
    let text = compose("adder", PROMPT, &seals(), answer, &config(false));
    let g = parse(text.as_bytes()).unwrap_or_else(|e| panic!("{}: {}\n{text}", e.line, e.why));
    assert_eq!(g.tasks.len(), 1);
    assert_eq!(g.model(Role::Coder), b"coder");
    assert_eq!(g.tasks[0].limit.get(Unit::Attempts), 3);
    assert_eq!(g.budget.get(Unit::Attempts), 3);
}

#[test]
fn a_refused_plan_goes_back_with_its_reason_then_the_fallback() {
    let s = Scratch::new("plan");
    let mut engine = Script::default()
        .answer("planner", "task add adds\nwrites add tests\nproves add tests/sealed/test_add.sh");
    let p =
        plan(&mut engine, s.path(), &config(false), "adder", PROMPT, &seals(), &Tree::default())
            .unwrap_or_else(|e| panic!("{e}"));
    assert!(!p.planned);
    assert_eq!(
        p.graph,
        parse(
            compose("adder", PROMPT, &seals(), &single(&seals(), &[]), &config(false)).as_bytes()
        )
        .unwrap_or_else(|e| panic!("{}", e.why))
    );
    let asked = engine.shown("planner");
    assert_eq!(asked.len(), 3);
    assert!(
        asked[1].contains("a task may not write a folder that holds a sealed test"),
        "{}",
        asked[1]
    );
    assert!(s.path().join("talk/0002-planner-2.txt").exists());
}

#[test]
fn a_good_plan_is_taken_at_once() {
    let s = Scratch::new("plan-good");
    let mut engine = Script::default().answer("planner", crate::project::PLAN);
    let p =
        plan(&mut engine, s.path(), &config(false), "adder", PROMPT, &seals(), &Tree::default())
            .unwrap_or_else(|e| panic!("{e}"));
    assert!(p.planned);
    assert_eq!(p.tokens, crate::script::COST);
    assert_eq!(engine.shown("planner").len(), 1);
}

#[test]
fn a_project_on_existing_code_falls_back_on_its_top_folders() {
    let mut base = Tree::default();
    for p in [
        "userland/libc/src/time/clock.rs",
        "userland/libc/Cargo.toml",
        "src/hw/wire.rs",
        "tests/old.rs",
    ] {
        base.files.insert(p.into(), b"x".to_vec());
    }
    let seals = vec![("tests/sealed/test_build.sh".to_string(), TEST.to_string())];
    let f = folders(&base);
    assert_eq!(f, ["src/hw", "tests", "userland/libc", "userland/libc/src/time"]);
    let text = compose("libc", PROMPT, &seals, &single(&seals, &f), &config(false));
    let g = parse(text.as_bytes()).unwrap_or_else(|e| panic!("{}: {}\n{text}", e.line, e.why));
    let writes: Vec<&[u8]> = g.tasks[0].writes.iter().map(|w| w.as_slice()).collect();
    assert_eq!(writes, [b"src".as_slice(), b"userland".as_slice()]);
}

#[test]
fn a_task_copied_from_the_worked_example_is_dropped_before_the_plan_is_read() {
    // The answer of the planner in the benchmark 08-reverse-lines, word for word.
    let answer = "task wordcount the word counting module\nwrites wordcount src\n\
proves wordcount tests/sealed/test_wordcount.py\n\ntask add src/add.sh\nwrites add src\n\
proves add tests/sealed/test_add.sh\nafter wordcount add\nafter wordcount";
    let text = compose("adder", PROMPT, &seals(), answer, &config(false));
    let g = parse(text.as_bytes()).unwrap_or_else(|e| panic!("{}: {}\n{text}", e.line, e.why));
    assert_eq!(g.tasks.len(), 1);
    assert_eq!(g.tasks[0].id, b"add");
    assert!(g.tasks[0].after.is_empty());
}

#[test]
fn a_malformed_line_of_the_projects_own_task_is_left_for_the_reader() {
    let answer = "task add adds\nwrites add src\nproves add";
    let text = compose("adder", PROMPT, &seals(), answer, &config(false));
    assert!(text.contains("\nproves add\n"), "{text}");
    assert!(parse(text.as_bytes()).is_err());
}
