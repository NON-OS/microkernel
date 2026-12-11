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

//! The model of each role is pinned by the SHA-256 of its file in the run
//! models.lock; a resumed run made with other models is refused, and a run
//! with the same ones goes on.

use std::fs;

use agent_forge::cli::{config, ids, lock, pins, Args};
use nonos_hash::sha256;

use crate::scratch::Scratch;

fn hexed(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn a_run_pins_its_models_and_refuses_to_go_on_with_others() {
    let s = Scratch::new("pins");
    let dir = s.path();
    for (f, text) in [("small.gguf", "small"), ("big.gguf", "big"), ("lora.gguf", "lora")] {
        fs::write(dir.join(f), text).unwrap_or_else(|e| panic!("{e}"));
    }
    let list = format!(
        "# models\nsmall {d}/small.gguf\nbig tide {d}/big.gguf\ntuned {d}/small.gguf {d}/lora.gguf\n",
        d = dir.display()
    );
    fs::write(dir.join("models.txt"), list).unwrap_or_else(|e| panic!("{e}"));
    let models_file = dir.join("models.txt").display().to_string();
    let args = Args::parse(["--models".to_string(), models_file].into_iter())
        .unwrap_or_else(|e| panic!("{e}"));
    let roles = ["small", "big", "tuned", "small"].map(String::from);
    let pinned = pins(&args, &roles, None).unwrap_or_else(|e| panic!("{e}"));
    let (small, big, lora) =
        (hexed(&sha256(b"small")), hexed(&sha256(b"big")), hexed(&sha256(b"lora")));
    assert_eq!(
        pinned,
        format!(
            "planner small llama {small} -\ncoder big tide {big} -\n\
             tester tuned llama {small} {lora}\nreviewer small llama {small} -\n"
        )
    );

    let up = pins(&args, &roles, Some("big")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        up,
        format!("{pinned}coder-up big tide {big} -\n"),
        "the larger coder is pinned too"
    );

    let run = dir.join("run");
    lock(&run, &pinned, false).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(fs::read_to_string(run.join("models.lock")).ok().as_deref(), Some(pinned.as_str()));
    lock(&run, &pinned, true).unwrap_or_else(|e| panic!("the same models go on: {e}"));

    fs::write(dir.join("big.gguf"), "another big").unwrap_or_else(|e| panic!("{e}"));
    let changed = pins(&args, &roles, None).unwrap_or_else(|e| panic!("{e}"));
    let refused = lock(&run, &changed, true).err().unwrap_or_default();
    assert!(refused.contains("was made with other models"), "{refused}");
    lock(&run, &changed, false).unwrap_or_else(|e| panic!("a fresh run takes any: {e}"));

    let missing = ["small", "absent", "small", "small"].map(String::from);
    assert!(pins(&args, &missing, None).is_err_and(|e| e.contains("coder's model absent")));
}

#[test]
fn the_coder_role_resolves_to_the_configured_model_and_its_id_is_logged() {
    let s = Scratch::new("pins-coder");
    let dir = s.path();
    for f in ["small.gguf", "big.gguf"] {
        fs::write(dir.join(f), f).unwrap_or_else(|e| panic!("{e}"));
    }
    let list = format!("small {d}/small.gguf\nbig tide {d}/big.gguf\n", d = dir.display());
    fs::write(dir.join("models.txt"), list).unwrap_or_else(|e| panic!("{e}"));
    let argv = ["--models", &dir.join("models.txt").display().to_string(), "--coder", "big"]
        .map(String::from);
    let argv = [
        argv.to_vec(),
        ["planner", "tester", "reviewer"]
            .iter()
            .flat_map(|r| [format!("--{r}"), "small".to_string()])
            .collect(),
    ]
    .concat();
    let args = Args::parse(argv.into_iter()).unwrap_or_else(|e| panic!("{e}"));
    let cfg = config(&args).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(cfg.models[1], "big", "the coder is the model --coder names");
    let line = ids(&pins(&args, &cfg.models, None).unwrap_or_else(|e| panic!("{e}")));
    let big = hexed(&sha256(b"big.gguf"));
    assert!(line.contains(&format!("coder=big@{}", &big[..12])), "{line}");
    assert!(
        line.starts_with("planner=small@") && line.ends_with(&hexed(&sha256(b"small.gguf"))[..12])
    );
}
