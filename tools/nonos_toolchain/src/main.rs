// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `nonos_toolchain`: pack a toolchain tree, or show a bundle.
//!
//! ```text
//! nonos_toolchain pack NAME TREE OUT BUDGET [--part BUNDLE]...
//! nonos_toolchain show BUNDLE
//! nonos_toolchain region OUT BUNDLE...
//! nonos_toolchain records OUT BUNDLE...
//! nonos_toolchain budget NAME
//! nonos_toolchain stick IMAGE RECORDS BUNDLE...
//! ```
//!
//! `pack` and `show` print the record the kernel bakes, the entry count,
//! the longest path and the size, one `key value` a line, for the build to
//! keep. `region` writes the `NONOS-TOOLS` partition; `records` writes the
//! records file the kernel is built with, and `join` one of several.
//! `budget` prints the bytes a bundle may take; `stick` lays the partition onto a stick image whose
//! kernel bakes RECORDS and prints its first and last sector.

use std::path::Path;
use std::process::ExitCode;

use nonos_toolchain::{
    budget, check_line, hex, join, pack, read, records, region, stick, PackError, Packed, Part,
};
use nonos_toolchain_bundle::{Index, Record};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let run = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["pack", name, tree, out, budget, rest @ ..] => pack_tree(name, tree, out, budget, rest),
        ["show", bundle] => show(bundle),
        ["region", out, bundles @ ..] if !bundles.is_empty() => from_bundles(out, bundles, region),
        ["records", out, bundles @ ..] if !bundles.is_empty() => {
            from_bundles(out, bundles, records)
        }
        ["join", out, files @ ..] if !files.is_empty() => from_bundles(out, files, join),
        ["budget", name] => budget_of(name),
        ["check", image, baked] => check_line(image, baked),
        ["stick", image, baked, bundles @ ..] if !bundles.is_empty() => {
            stick_image(image, baked, bundles)
        }
        _ => {
            Err("usage: nonos_toolchain pack|show|region|records|join|budget|stick|check"
                .to_owned())
        }
    };
    match run {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn pack_tree(name: &str, tree: &str, out: &str, budget: &str, rest: &[&str]) -> Result<(), String> {
    let budget: u64 = budget.parse().map_err(|_| format!("pack: budget {budget}"))?;
    let mut parts = Vec::new();
    let mut flags = rest.iter();
    while let Some(flag) = flags.next() {
        match (*flag, flags.next()) {
            ("--part", Some(path)) => parts.push(part(path)?),
            _ => return Err(format!("pack: argument {flag}")),
        }
    }
    let leaves = read(Path::new(tree)).map_err(|e| e.to_string())?;
    let packed = pack(name, &leaves, &parts, budget).map_err(|e| e.to_string())?;
    std::fs::write(out, &packed.file)
        .map_err(|e| PackError::Io(out.to_owned(), e.to_string()).to_string())?;
    print_record(&packed);
    Ok(())
}

fn part(path: &str) -> Result<Part, String> {
    let file = std::fs::read(path).map_err(|e| format!("pack: part {path}: {e}"))?;
    Part::of(file).map_err(|e| format!("pack: part {path}: {e}"))
}

fn show(bundle: &str) -> Result<(), String> {
    let file = std::fs::read(bundle).map_err(|e| format!("show: {bundle}: {e}"))?;
    let record = Record::of(&file).map_err(|e| format!("show: {bundle}: {e}"))?;
    let index = Index::parse(&file, record.body_len).map_err(|e| format!("show: {e}"))?;
    let longest = (0..index.len()).filter_map(|i| index.get(i)).map(|e| e.path.len()).max();
    print_record(&Packed { entries: index.len(), longest: longest.unwrap_or(0), file, record });
    Ok(())
}

/// What a set of bundle files builds: a region or a records file.
type Build = fn(&[Vec<u8>]) -> Result<Vec<u8>, PackError>;

fn read_all(paths: &[&str]) -> Result<Vec<Vec<u8>>, String> {
    paths.iter().map(|p| std::fs::read(p).map_err(|e| format!("{p}: {e}"))).collect()
}

fn from_bundles(out: &str, paths: &[&str], build: Build) -> Result<(), String> {
    let bundles = read_all(paths)?;
    let file = build(&bundles).map_err(|e| e.to_string())?;
    std::fs::write(out, &file).map_err(|e| format!("{out}: {e}"))
}

fn budget_of(name: &str) -> Result<(), String> {
    let bytes = budget(name).ok_or_else(|| PackError::NoBudget(name.to_owned()).to_string())?;
    println!("{bytes}");
    Ok(())
}

fn stick_image(image: &str, baked: &str, paths: &[&str]) -> Result<(), String> {
    let records = std::fs::read(baked).map_err(|e| format!("stick: {baked}: {e}"))?;
    let at = stick(Path::new(image), &records, &read_all(paths)?).map_err(|e| e.to_string())?;
    println!("first {}\nlast {}", at.first, at.last);
    Ok(())
}

fn print_record(p: &Packed) {
    println!("name {}", p.record.name.as_str());
    println!("root {}", hex(&p.record.root));
    println!("body {}", p.record.body_len);
    println!("table {}", p.record.table_len);
    println!("chunks {}", p.record.chunk_count());
    println!("entries {}", p.entries);
    println!("longest {}", p.longest);
    println!("size {}", p.file.len());
}
