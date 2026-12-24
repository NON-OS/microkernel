// NONOS Operating System (AGPL-3.0-or-later)
//! The build of the start table: it watches the table file, bakes the
//! table of no row when the set holds none, checks a row only through the
//! rule, and the names it scans are the ones the kernel takes.

fn flat(file: &str) -> String {
    let src = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{file}: {e}"));
    src.split_whitespace().collect()
}

#[test]
fn the_build_watches_the_table_file_itself() {
    let f = flat("../../build_toolchain_starts.rs");
    let at = |s: &str| f.find(s).unwrap_or_else(|| panic!("no {s}"));
    assert!(
        at("letbytes=iffile.is_file(){")
            < at("println!(\"cargo:rerun-if-changed={}\",file.display());")
    );
    assert!(at("cargo:rerun-if-changed={}\",file.display()") < at("std::fs::read(&file)"));
}

#[test]
fn a_set_with_no_table_bakes_the_table_of_no_row() {
    let f = flat("../../build_toolchain_starts.rs");
    assert!(f.contains("}else{write_starts(&[])"));
    let at = |s: &str| f.find(s).unwrap_or_else(|| panic!("no {s}"));
    assert!(
        at("matchparse_starts(&bytes){Ok(rows)=>rows,Err(e)=>panic!(")
            < at("std::fs::write(&out,&bytes)")
    );
    let check = "check(trust,&manifest,records,&rows,&file);";
    assert!(at("if!rows.is_empty(){") < at(check));
    assert!(at(check) < at("std::fs::write(&out,&bytes)"));
    assert!(f.contains("ifletSome(why)=row_refusal(&row,signed.as_ref(),&set){panic!("));
}

#[test]
fn the_build_reads_the_table_after_the_trust_set_is_named() {
    let f = flat("../../build_baked_trust.rs");
    let at = |s: &str| f.find(s).unwrap_or_else(|| panic!("no {s}"));
    assert!(
        at("cargo:rustc-env=NONOS_BAKED_TRUST=")
            < at("starts::declare_toolchain_starts(&dir,&records);")
    );
}

#[test]
fn the_scan_finds_the_names_the_kernel_takes() {
    let tree = std::path::Path::new("../..");
    let taken = crate::names::taken(tree);
    for name in ["tool.cc-test", "tool.grex", "endpoint.tool.grex.reply", "tool.linux", "acpi"] {
        assert!(taken.iter().any(|t| t == name), "{name} not found");
    }
    let trees = crate::names::trees(tree);
    assert!(trees.contains(&("tool.go-test".to_string(), None)));
    assert_eq!(trees.len(), 3);
    let row = |b: &str| format!("    ToolTree {{\n        service: \"tool.cargo\",\n{b}    }},\n");
    let some = row("        bundle: Some(\"rustc\"),\n");
    let read = crate::names::trees_in(&some).expect("read");
    assert_eq!(read, [("tool.cargo".to_string(), Some("rustc".to_string()))]);
    assert_eq!(crate::names::trees_in(&format!("{}{}", row(""), "bundle: None,\n")), None);
    assert!(crate::names::families().contains(&"driver"));
    assert_eq!(
        crate::names::literals("a \"tool.x\" b \"Not\" \"\" \"systems.nonos.y\""),
        ["tool.x", "systems.nonos.y"]
    );
}
