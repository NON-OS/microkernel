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

//! `forge new <prompt> [<folder>]`: from a prompt to a program in a folder, its
//! sealed tests approved once on the way; `forge run <folder>` builds it again.
//! `forge seal <project>`: the seal root of the tests of a project, for its user
//! to approve. `forge run <project> <run> --approve <root> --approver <key>
//! --models <file> --server <llama-server>`: the agents build it. `forge
//! replay <run> [--events on]`: the log of the run, checked and folded. `forge
//! bench <benchmark> <runs> --approver <key> ...`: the autonomy benchmark;
//! `forge bench-check <benchmark> <scratch>`: that each of its projects is fair.
//! `forge examples <runs> <out>`: the verified examples the runs gave. `forge
//! apply <project> <run> --repo <repo>`: the changes of a shipped run, written back.
//! `forge check <project> <scratch>`: its sealed tests, run on its starting code.
//! `forge spec <prompt> <project>`: the spec and sealed tests, written from a prompt.
//! `forge hall <goal> <project>`: the spec, sealed tests and plan, for one approval.
//! `forge pack <out> --adapter <gguf> ...`: a LoRA adapter as a skill pack.
//! `forge verify <run>`: a shipped run and its receipt, checked from its files.
//! `forge export <run> <app> --name <name>`: a shipped Rust run as a NONOS app.
//! `forge testers <runs>`: how often testers' tests fail on sealed-green code.
//! `forge passes <model> <threads> <talk>...`: the tokens each wave makes.

use std::io::stdin;
use std::path::Path;
use std::process::ExitCode;

use agent_forge::cli::{
    apply, bench, bench_check, check, config, examples, hall, new, pack, passes, read_project,
    rebuild, replay, report, run, seal_root_of, spec, testers, Args,
};
use agent_forge::forge::{audit, export};
use agent_graph::hash::hex;

fn main() -> ExitCode {
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(why) => return fail(&why),
    };
    let words: Vec<&str> = args.words.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
        ["seal", project] => read_project(Path::new(project)).map(|(_, seals)| {
            seals.iter().for_each(|(p, _)| println!("sealed  {p}"));
            println!("root    {}", String::from_utf8_lossy(&hex(&seal_root_of(&seals))));
        }),
        ["new", prompt] => new(&args, prompt, None, &mut stdin().lock()).map(|s| print!("{s}")),
        ["new", prompt, dir] => new(&args, prompt, Some(dir), &mut stdin().lock()).map(|s| print!("{s}")),
        ["run", folder] => rebuild(&args, Path::new(folder), &mut stdin().lock()).map(|s| print!("{s}")),
        ["run", project, dir] => run(&args, Path::new(project), Path::new(dir)).map(|o| {
            println!("tasks {} merged {} shipped {}", o.tasks, o.merged, o.shipped);
        }),
        ["bench", suite, runs] => bench(&args, Path::new(suite), Path::new(runs)).map(|s| print!("{s}")),
        ["bench-check", suite, scratch] => config(&args).and_then(|c| bench_check(Path::new(suite), Path::new(scratch), &c.tools)).map(|s| print!("{s}")),
        ["examples", runs, out] => examples(Path::new(runs), Path::new(out)).map(|s| print!("{s}")),
        ["apply", project, run] => args
            .need("repo")
            .and_then(|repo| apply(Path::new(project), Path::new(run), Path::new(repo)))
            .map(|s| print!("{s}")),
        ["check", project, scratch] => config(&args)
            .and_then(|c| check(Path::new(project), args.get("repo").map(Path::new), Path::new(scratch), &c.tools))
            .map(|s| print!("{s}")),
        ["testers", runs] => testers(Path::new(runs)).map(|s| print!("{s}")),
        ["passes", model, threads, talks @ ..] => passes(&args, Path::new(model), threads, talks).map(|s| print!("{s}")),
        ["report", runs] => report(Path::new(runs)).map(|s| print!("{s}")),
        ["export", run, app] => args.need("name").and_then(|name| export(Path::new(run), Path::new(app), name)).map(|e| {
            println!("app {}\ndescription {}", e.folder.display(), e.description);
        }),
        ["verify", dir] => audit(Path::new(dir)).map(|s| print!("{s}")),
        ["pack", out] => pack(&args, Path::new(out)).map(|s| print!("{s}")),
        ["hall", goal, project] => hall(&args, Path::new(goal), Path::new(project)).map(|s| print!("{s}")),
        ["spec", prompt, project] => spec(&args, Path::new(prompt), Path::new(project)).map(|s| print!("{s}")),
        ["replay", dir] => {
            replay(Path::new(dir), args.get("events") == Some("on")).map(|s| print!("{s}"))
        }
        _ => {
            Err("usage: forge new <prompt> [<folder>] | run <folder> | seal <project> | run <project> <run> ... | replay <run> | bench <benchmark> <runs> ..."
                .into())
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => fail(&why),
    }
}

fn fail(why: &str) -> ExitCode {
    eprintln!("forge: {why}");
    ExitCode::from(1)
}
